use async_trait::async_trait;
use sqlx::{PgPool, query, query_as};

use crate::{
    domain::tag::Tag,
    providers::{
        db_tags_repository::row::TagRow,
        utils::{map_to_failed_query, parse_insert_error},
    },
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
            .map_err(map_to_failed_query)?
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

    async fn create(&self, tag: Tag) -> Result<Tag, RepositoryError> {
        query!(
            r#"
            insert into tags (id, label, color) values ($1, $2, $3);
        "#,
            tag.id,
            tag.label.as_str(),
            tag.color.to_string(),
        )
        .execute(&self.pool)
        .await
        .map_err(|e| parse_insert_error(e, tag.label.as_str().to_string()))?;

        Ok(tag)
    }
}

#[cfg(test)]
mod tests {
    use sqlx::query;
    use uuid::Uuid;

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

    async fn assert_tag_in_db(repository: &DbTagsRepository, tag: &Tag) {
        let tags = repository
            .find_many_by_labels(&[tag.label.as_str().to_string()])
            .await
            .unwrap();

        assert_eq!(tags.len(), 1);
        assert_eq!(*tag, tags[0]);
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

    #[sqlx::test]
    async fn creates_single_tag(pool: PgPool) {
        let repository = DbTagsRepository::new(pool);
        let tag = Tag::new(
            Uuid::now_v7(),
            TagLabel::parse("beach".to_string()).unwrap(),
            Color::parse("#ff0000".to_string()).unwrap(),
        );

        repository.create(tag.clone()).await.unwrap();

        assert_tag_in_db(&repository, &tag).await;
    }

    #[sqlx::test]
    async fn rejects_creation_of_new_tag_with_the_same_label(pool: PgPool) {
        let repository = DbTagsRepository::new(pool);
        let tag = Tag::new(
            Uuid::now_v7(),
            TagLabel::parse("beach".to_string()).unwrap(),
            Color::parse("#ff0000".to_string()).unwrap(),
        );
        let tag_with_duplicated_label = Tag::new(
            Uuid::now_v7(),
            TagLabel::parse("beach".to_string()).unwrap(),
            Color::parse("#00ff00".to_string()).unwrap(),
        );

        repository.create(tag.clone()).await.unwrap();
        let duplicated_tag_result = repository.create(tag_with_duplicated_label).await;

        assert!(matches!(
            duplicated_tag_result,
            Err(RepositoryError::AlreadyExists(label)) if label == tag.label.as_str()
        ));
        assert_tag_in_db(&repository, &tag).await;
    }

    #[sqlx::test]
    async fn rejects_creation_of_new_tag_with_the_same_label_but_different_case(pool: PgPool) {
        let repository = DbTagsRepository::new(pool);
        let tag = Tag::new(
            Uuid::now_v7(),
            TagLabel::parse("beach".to_string()).unwrap(),
            Color::parse("#ff0000".to_string()).unwrap(),
        );
        let tag_with_duplicated_label = Tag::new(
            Uuid::now_v7(),
            TagLabel::parse("Beach".to_string()).unwrap(),
            Color::parse("#00ff00".to_string()).unwrap(),
        );

        repository.create(tag.clone()).await.unwrap();
        let duplicated_tag_result = repository.create(tag_with_duplicated_label).await;

        assert!(matches!(
            duplicated_tag_result,
            Err(RepositoryError::AlreadyExists(label)) if label == tag.label.as_str()
        ));
        assert_tag_in_db(&repository, &tag).await;
    }
}
