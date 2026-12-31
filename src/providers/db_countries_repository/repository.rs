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
    use tokio::join;
    use uuid::Uuid;

    use crate::domain::{color::Color, country_name::CountryName, tag_label::TagLabel};

    use super::*;
    const COUNTRY_CODE: &str = "PL";

    async fn create_default_country(
        repository: &DbCountriesRepository,
        labels: Vec<&str>,
    ) -> Country {
        create_country(repository, COUNTRY_CODE, labels).await
    }

    async fn create_country(
        repository: &DbCountriesRepository,
        code: &str,
        labels: Vec<&str>,
    ) -> Country {
        let mut country = Country::new(
            CountryName::parse(format!("Country-{code}")).unwrap(),
            CountryCode::parse(code.to_string()).unwrap(),
        );

        if !labels.is_empty() {
            let mut tags = vec![];

            for label in labels {
                let tag = create_tag(&repository.pool, label).await;
                tags.push(tag);
            }

            tags.sort_by(|t1, t2| t1.label.cmp(&t2.label));

            country = country.with_tags(tags);
        }

        repository.create(country).await.unwrap()
    }

    async fn create_tag(pool: &PgPool, label: &str) -> Tag {
        let raw_tag = query!(
            r#"
                insert into tags(label, color)
                values ($1, '#ff0000')
                on conflict (label) do select
                returning id, label, color;
            "#,
            label,
        )
        .fetch_one(pool)
        .await
        .unwrap();

        Tag::new(
            raw_tag.id,
            TagLabel::parse(raw_tag.label).unwrap(),
            Color::parse(raw_tag.color).unwrap(),
        )
    }

    fn compare_country(country1: &Country, country2: &Country) {
        assert_eq!(country1.code, country2.code);
        assert_eq!(country1.name, country2.name);
        assert_eq!(country1.is_visited, country2.is_visited);
        assert_eq!(country1.tags, country2.tags);
    }

    #[sqlx::test]
    async fn returns_country_without_tags(pool: PgPool) {
        let repository = DbCountriesRepository::new(pool);
        let country_code = CountryCode::parse(COUNTRY_CODE.to_string()).unwrap();
        let default_country = create_default_country(&repository, vec![]).await;

        let country = repository
            .find_one_by_code(&country_code)
            .await
            .unwrap()
            .unwrap();

        compare_country(&default_country, &country);
    }

    #[sqlx::test]
    async fn returns_country_with_sorted_tags(pool: PgPool) {
        let repository = DbCountriesRepository::new(pool);
        let country_code = CountryCode::parse(COUNTRY_CODE.to_string()).unwrap();
        let default_country = create_default_country(&repository, vec!["climbing", "beach"]).await;

        let country = repository
            .find_one_by_code(&country_code)
            .await
            .unwrap()
            .unwrap();

        compare_country(&default_country, &country);
    }

    #[sqlx::test]
    async fn returns_none_for_unknown_code(pool: PgPool) {
        let repository = DbCountriesRepository::new(pool);
        create_default_country(&repository, vec![]).await;

        let country = repository
            .find_one_by_code(&CountryCode::parse("UN".to_string()).unwrap())
            .await
            .unwrap();

        assert!(country.is_none());
    }

    #[sqlx::test]
    async fn returns_not_found_for_unknown_code_when_marking_as_visited(pool: PgPool) {
        let repository = DbCountriesRepository::new(pool);
        let unknown_country_code = "UN";
        create_default_country(&repository, vec![]).await;

        let result = repository
            .mark_as_visited(&CountryCode::parse(unknown_country_code.to_string()).unwrap())
            .await;

        assert!(matches!(result, Err(RepositoryError::NotFound(_))));
    }

    #[sqlx::test]
    async fn marks_country_as_visited(pool: PgPool) {
        let repository = DbCountriesRepository::new(pool);
        let country_code = CountryCode::parse(COUNTRY_CODE.to_string()).unwrap();
        let another_country_code = CountryCode::parse("ES".to_string()).unwrap();
        create_default_country(&repository, vec!["climbing"]).await;
        create_country(&repository, another_country_code.as_str(), vec!["beach"]).await;

        let marked_country = repository.mark_as_visited(&country_code).await.unwrap();
        let country = repository
            .find_one_by_code(&country_code)
            .await
            .unwrap()
            .unwrap();
        let another_country = repository
            .find_one_by_code(&another_country_code)
            .await
            .unwrap()
            .unwrap();

        assert!(country.is_visited);
        assert!(!another_country.is_visited);
        compare_country(&marked_country, &country);
    }

    #[sqlx::test]
    async fn returns_empty_list_if_no_countries(pool: PgPool) {
        let repository = DbCountriesRepository::new(pool);

        let countries = repository.all().await.unwrap();

        assert!(countries.is_empty());
    }

    #[sqlx::test]
    async fn returns_three_countries_with_different_set_of_tags(pool: PgPool) {
        let repository = DbCountriesRepository::new(pool);
        join!(
            create_country(&repository, "PL", vec!["trekking", "beach"]),
            create_country(&repository, "ES", vec!["climbing", "beach"]),
            create_country(&repository, "PT", vec![])
        );

        let countries = repository.all().await.unwrap();

        assert_eq!(countries.len(), 3);
        assert_eq!(countries[0].code.as_str(), "ES");
        assert_eq!(countries[0].tags.len(), 2);
        assert_eq!(
            countries[0].tags[0].label,
            TagLabel::parse("beach".to_string()).unwrap()
        );
        assert_eq!(
            countries[0].tags[1].label,
            TagLabel::parse("climbing".to_string()).unwrap()
        );
        assert_eq!(countries[1].code.as_str(), "PL");
        assert_eq!(countries[1].tags.len(), 2);
        assert_eq!(
            countries[1].tags[0].label,
            TagLabel::parse("beach".to_string()).unwrap()
        );
        assert_eq!(
            countries[1].tags[1].label,
            TagLabel::parse("trekking".to_string()).unwrap()
        );
        assert_eq!(countries[2].code.as_str(), "PT");
        assert!(countries[2].tags.is_empty());
    }

    #[sqlx::test]
    async fn creates_country_with_no_tags(pool: PgPool) {
        let repository = DbCountriesRepository::new(pool);
        let country = Country::new(
            CountryName::parse("Poland".to_string()).unwrap(),
            CountryCode::parse("PL".to_string()).unwrap(),
        );

        repository.create(country.clone()).await.unwrap();
        let row = repository
            .find_one_by_code(&country.code)
            .await
            .unwrap()
            .unwrap();

        compare_country(&country, &row);
    }

    #[sqlx::test]
    async fn creates_country_with_two_tags(pool: PgPool) {
        let repository = DbCountriesRepository::new(pool);
        let (tag1, tag2) = join!(
            create_tag(&repository.pool, "climbing"),
            create_tag(&repository.pool, "beach")
        );
        let tags = vec![tag2, tag1];
        let country = Country::new(
            CountryName::parse("Poland".to_string()).unwrap(),
            CountryCode::parse("PL".to_string()).unwrap(),
        )
        .with_tags(tags);

        repository.create(country.clone()).await.unwrap();
        let row = repository
            .find_one_by_code(&country.code)
            .await
            .unwrap()
            .unwrap();

        compare_country(&country, &row);
    }

    #[sqlx::test]
    async fn rejects_creation_of_country_with_code_that_already_exists(pool: PgPool) {
        let repository = DbCountriesRepository::new(pool);
        let default_country = create_default_country(&repository, vec![]).await;
        let country = Country::new(
            CountryName::parse("Poland".to_string()).unwrap(),
            CountryCode::parse("PL".to_string()).unwrap(),
        );

        let create_result = repository.create(country.clone()).await;
        let find_result = repository
            .find_one_by_code(&country.code)
            .await
            .unwrap()
            .unwrap();

        assert!(matches!(
            create_result,
            Err(RepositoryError::AlreadyExists(_))
        ));
        compare_country(&default_country, &find_result);
    }

    #[sqlx::test]
    async fn rejects_creation_of_country_with_tag_that_not_exist(pool: PgPool) {
        let repository = DbCountriesRepository::new(pool);
        let country = Country::new(
            CountryName::parse("Poland".to_string()).unwrap(),
            CountryCode::parse("PL".to_string()).unwrap(),
        )
        .with_tags(vec![Tag::new(
            Uuid::now_v7(),
            TagLabel::parse("climbing".to_string()).unwrap(),
            Color::parse("#ff0000".to_string()).unwrap(),
        )]);

        let create_result = repository.create(country.clone()).await;
        let find_result = repository.find_one_by_code(&country.code).await.unwrap();

        assert!(matches!(
            create_result,
            Err(RepositoryError::FailedQuery(_))
        ));
        assert!(find_result.is_none());
    }
}
