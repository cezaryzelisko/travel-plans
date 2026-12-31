use async_trait::async_trait;
use sqlx::{PgPool, query_as};

use crate::{
    domain::tag::Tag,
    providers::db_tags_repository::row::TagRow,
    repositories::{repository_error::RepositoryError, tags_repository::TagsRepository},
};

pub struct DbTagsRepository {
    pool: PgPool,
}

impl DbTagsRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn map_all(results: Result<Vec<TagRow>, sqlx::Error>) -> Result<Vec<Tag>, RepositoryError> {
        results
            .map_err(|e| RepositoryError::FailedQuery(e.into()))?
            .into_iter()
            .map(Tag::try_from)
            .collect::<Result<Vec<_>, _>>()
    }
}

#[async_trait]
impl TagsRepository for DbTagsRepository {
    async fn all(&self) -> Result<Vec<Tag>, RepositoryError> {
        let results = query_as!(TagRow, "select id, label, color from tags order by label")
            .fetch_all(&self.pool)
            .await;

        Self::map_all(results)
    }

    async fn find_many_by_labels(&self, labels: &[String]) -> Result<Vec<Tag>, RepositoryError> {
        let results = query_as!(
            TagRow,
            "select id, label, color from tags where label = any($1) order by label",
            labels
        )
        .fetch_all(&self.pool)
        .await;

        Self::map_all(results)
    }
}

#[cfg(test)]
mod tests {
    use sqlx::query;

    use crate::domain::{color::Color, tag_label::TagLabel};

    use super::*;

    async fn insert_test_row(pool: &PgPool, label: &str, color: &str) {
        query!(
            "insert into tags(label, color) values ($1, $2);",
            label,
            color
        )
        .execute(pool)
        .await
        .unwrap();
    }

    #[sqlx::test]
    async fn returns_only_known_tags(pool: PgPool) {
        insert_test_row(&pool, "trekking", "#00ff00").await;
        insert_test_row(&pool, "climbing", "#ff0000").await;
        insert_test_row(&pool, "beach", "#0000ff").await;
        let repository = DbTagsRepository::new(pool);
        let labels = vec![
            "beach".to_string(),
            "climbing".to_string(),
            "not-known-label".to_string(),
        ];

        let tags = repository.find_many_by_labels(&labels).await.unwrap();

        assert_eq!(tags.len(), 2);
        assert_eq!(tags[0].label, TagLabel::parse("beach".to_string()).unwrap());
        assert_eq!(tags[0].color, Color::parse("#0000ff".to_string()).unwrap());
        assert_eq!(
            tags[1].label,
            TagLabel::parse("climbing".to_string()).unwrap()
        );
        assert_eq!(tags[1].color, Color::parse("#ff0000".to_string()).unwrap());
    }

    #[sqlx::test]
    async fn returns_empty_list_if_no_labels_are_found(pool: PgPool) {
        insert_test_row(&pool, "climbing", "#ff0000").await;
        insert_test_row(&pool, "beach", "#0000ff").await;
        let repository = DbTagsRepository::new(pool);
        let labels = vec!["scuba diving".to_string()];

        let tags = repository.find_many_by_labels(&labels).await.unwrap();

        assert!(tags.is_empty());
    }

    #[sqlx::test]
    async fn returns_empty_list_if_no_labels_are_provided(pool: PgPool) {
        insert_test_row(&pool, "climbing", "#ff0000").await;
        insert_test_row(&pool, "beach", "#0000ff").await;
        let repository = DbTagsRepository::new(pool);
        let labels = vec![];

        let tags = repository.find_many_by_labels(&labels).await.unwrap();

        assert!(tags.is_empty());
    }

    #[sqlx::test]
    async fn returns_sorted_tags(pool: PgPool) {
        insert_test_row(&pool, "climbing", "#ff0000").await;
        insert_test_row(&pool, "beach", "#0000ff").await;
        let repository = DbTagsRepository::new(pool);

        let tags = repository.all().await.unwrap();

        assert_eq!(tags.len(), 2);
        assert_eq!(tags[0].label, TagLabel::parse("beach".to_string()).unwrap());
        assert_eq!(tags[0].color, Color::parse("#0000ff".to_string()).unwrap());
        assert_eq!(
            tags[1].label,
            TagLabel::parse("climbing".to_string()).unwrap()
        );
        assert_eq!(tags[1].color, Color::parse("#ff0000".to_string()).unwrap());
    }

    #[sqlx::test]
    async fn returns_empty_list(pool: PgPool) {
        let repository = DbTagsRepository::new(pool);

        let tags = repository.all().await.unwrap();

        assert!(tags.is_empty());
    }
}
