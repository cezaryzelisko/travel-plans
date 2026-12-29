use std::collections::HashMap;

use async_trait::async_trait;
use sqlx::{PgPool, query, query_as};
use tokio::try_join;

use crate::{
    domain::{country::Country, country_code::CountryCode, tag::Tag},
    providers::db_countries_repository::row::{CountryRow, CountryTagRow},
    repositories::{countries_repository::CountriesRepository, repository_error::RepositoryError},
};

pub struct DbCountriesRepository {
    pool: PgPool,
}

impl DbCountriesRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn find_all_raw_countries(&self) -> Result<Vec<CountryRow>, RepositoryError> {
        query_as!(
            CountryRow,
            r#"
                select code, name, is_visited 
                from countries
                order by code
            "#
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Self::map_to_failed_query)
    }

    async fn find_all_raw_tags(&self) -> Result<Vec<CountryTagRow>, RepositoryError> {
        query_as!(
            CountryTagRow,
            r#"
                select ct.country_code, t.id, t.label, t.color
                from country_tags ct
                join tags t on t.id = ct.tag_id
                order by t.label
            "#
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Self::map_to_failed_query)
    }

    async fn find_all_raw_tags_by_country_code(
        &self,
        country_code: &CountryCode,
    ) -> Result<Vec<CountryTagRow>, RepositoryError> {
        query_as!(
            CountryTagRow,
            r#"
                select ct.country_code, t.id, t.label, t.color
                from country_tags ct
                join tags t on t.id = ct.tag_id
                where ct.country_code = $1
                order by t.label
            "#,
            country_code.as_str()
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Self::map_to_failed_query)
    }

    fn map_to_failed_query(error: sqlx::Error) -> RepositoryError {
        RepositoryError::FailedQuery(error.into())
    }

    async fn attach_tags_if_country_exists(
        &self,
        raw_country_option: Option<CountryRow>,
        country_code: &CountryCode,
    ) -> Result<Option<Country>, RepositoryError> {
        let Some(raw_country) = raw_country_option else {
            return Ok(None);
        };

        let tags = self
            .find_all_raw_tags_by_country_code(country_code)
            .await?
            .into_iter()
            .map(Tag::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        let country = Country::try_from(raw_country)?.with_tags(tags);

        Ok(Some(country))
    }
}

#[async_trait]
impl CountriesRepository for DbCountriesRepository {
    async fn all(&self) -> Result<Vec<Country>, RepositoryError> {
        let (raw_countries, country_tags) =
            try_join!(self.find_all_raw_countries(), self.find_all_raw_tags())?;
        let mut country_tags_map: HashMap<String, Vec<Tag>> = HashMap::new();
        let mut countries = vec![];

        for tag in country_tags {
            country_tags_map
                .entry(tag.country_code.clone())
                .or_default()
                .push(Tag::try_from(tag)?);
        }

        for raw_country in raw_countries {
            let tags = country_tags_map
                .remove(&raw_country.code)
                .unwrap_or_default();
            let country = Country::try_from(raw_country)?.with_tags(tags);

            countries.push(country);
        }

        Ok(countries)
    }

    async fn create(&self, country: Country) -> Result<Country, RepositoryError> {
        let mut tx = self.pool.begin().await.map_err(Self::map_to_failed_query)?;

        query!(
            r#"
                insert into countries (code, name, is_visited)
                values ($1, $2, $3)
            "#,
            country.code.as_str(),
            country.name.as_str(),
            country.is_visited
        )
        .execute(&mut *tx)
        .await
        .map_err(|e| {
            if let Some(db_error) = e.as_database_error()
                && db_error.is_unique_violation()
            {
                return RepositoryError::AlreadyExists(country.code.to_string());
            }

            Self::map_to_failed_query(e)
        })?;

        let tag_ids = country.tags.iter().map(|tag| tag.id).collect::<Vec<_>>();
        query!(
            r#"
                insert into country_tags (country_code, tag_id)
                select $1, unnest($2::uuid[])
            "#,
            country.code.as_str(),
            &tag_ids,
        )
        .execute(&mut *tx)
        .await
        .map_err(Self::map_to_failed_query)?;

        tx.commit().await.map_err(Self::map_to_failed_query)?;

        Ok(country)
    }

    async fn find_one_by_code(
        &self,
        code: &CountryCode,
    ) -> Result<Option<Country>, RepositoryError> {
        let raw_country_option = query_as!(
            CountryRow,
            r#"
                select code, name, is_visited
                from countries
                where code = $1
            "#,
            code.as_str(),
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(Self::map_to_failed_query)?;

        self.attach_tags_if_country_exists(raw_country_option, code)
            .await
    }

    async fn mark_as_visited(
        &self,
        country_code: &CountryCode,
    ) -> Result<Country, RepositoryError> {
        let raw_country_option = query_as!(
            CountryRow,
            r#"
                update countries
                set is_visited = true
                where code = $1
                returning code, name, is_visited
            "#,
            country_code.as_str(),
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(Self::map_to_failed_query)?;

        let country_option = self
            .attach_tags_if_country_exists(raw_country_option, country_code)
            .await?;

        country_option.ok_or_else(|| RepositoryError::NotFound(country_code.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use crate::domain::{color::Color, country_name::CountryName};

    use super::*;
    const COUNTRY_CODE: &str = "PL";

    async fn create_default_country(
        repository: &DbCountriesRepository,
        with_tags: bool,
    ) -> Country {
        let mut country = Country::new(
            CountryName::parse("Poland".to_string()).unwrap(),
            CountryCode::parse(COUNTRY_CODE.to_string()).unwrap(),
        );

        if with_tags {
            let tags = create_default_tags(&repository.pool).await;
            country = country.with_tags(tags);
        }

        repository.create(country).await.unwrap()
    }

    async fn create_default_tags(pool: &PgPool) -> Vec<Tag> {
        let raw_tags = query!(
            r#"
                insert into tags(label, color)
                values ('climbing', '#ff0000'), ('beach', '#0000ff')
                returning id, label, color;
            "#,
        )
        .fetch_all(pool)
        .await
        .unwrap();
        let tags = raw_tags
            .into_iter()
            .map(|r| Tag::new(r.id, r.label, Color::parse(r.color).unwrap()))
            .collect::<Vec<_>>();

        tags
    }

    #[sqlx::test]
    async fn returns_country_without_tags(pool: PgPool) {
        let repository = DbCountriesRepository::new(pool);
        let country_code = CountryCode::parse(COUNTRY_CODE.to_string()).unwrap();
        let default_country = create_default_country(&repository, false).await;

        let country = repository
            .find_one_by_code(&country_code)
            .await
            .unwrap()
            .unwrap();

        assert_eq!(default_country.code, country.code);
        assert_eq!(default_country.name, country.name);
        assert_eq!(default_country.is_visited, country.is_visited);
        assert_eq!(default_country.tags, country.tags);
    }
}
