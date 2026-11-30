use std::{
    collections::BTreeMap,
    sync::{RwLock, RwLockReadGuard},
};

use async_trait::async_trait;

use crate::{
    domain::{color::Color, tag::Tag},
    repositories::{repository_error::RepositoryError, tags_repository::TagsRepository},
};

pub struct InMemoryTagsRepository {
    tags: RwLock<BTreeMap<String, Tag>>,
}

impl InMemoryTagsRepository {
    const REPO_PARSE_MESSAGE: &str = "hardcoded version of repo";

    pub fn new() -> Self {
        let beach = Tag::new(
            "beach".to_string(),
            Color::parse("#0000ff".to_string()).expect(Self::REPO_PARSE_MESSAGE),
        );
        let climbing = Tag::new(
            "climbing".to_string(),
            Color::parse("#ff0000".to_string()).expect(Self::REPO_PARSE_MESSAGE),
        );

        Self {
            tags: RwLock::new(BTreeMap::from([
                (climbing.label.clone(), climbing),
                (beach.label.clone(), beach),
            ])),
        }
    }

    fn read_tags(&self) -> Result<RwLockReadGuard<'_, BTreeMap<String, Tag>>, RepositoryError> {
        self.tags
            .read()
            .map_err(|e| RepositoryError::UnknownState(e.to_string()))
    }
}

#[async_trait]
impl TagsRepository for InMemoryTagsRepository {
    async fn all(&self) -> Result<Vec<Tag>, RepositoryError> {
        Ok(self.read_tags()?.values().cloned().collect())
    }

    async fn find_many_by_labels(&self, labels: &[String]) -> Result<Vec<Tag>, RepositoryError> {
        let read_handle = self.read_tags()?;
        let tags = labels
            .iter()
            .filter_map(|raw| read_handle.get(raw))
            .cloned()
            .collect();

        Ok(tags)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn returns_only_known_tags() {
        let repository = InMemoryTagsRepository::new();
        let labels = vec![
            "beach".to_string(),
            "climbing".to_string(),
            "not-known-label".to_string(),
        ];

        let tags = repository.find_many_by_labels(&labels).await.unwrap();

        assert_eq!(
            tags,
            vec![
                Tag::new(
                    "beach".to_string(),
                    Color::parse("#0000ff".to_string()).unwrap()
                ),
                Tag::new(
                    "climbing".to_string(),
                    Color::parse("#ff0000".to_string()).unwrap()
                )
            ]
        )
    }

    #[tokio::test]
    async fn returns_sorted_tags() {
        let repository = InMemoryTagsRepository::new();

        let tags = repository.all().await.unwrap();

        assert_eq!(
            tags,
            vec![
                Tag::new(
                    "beach".to_string(),
                    Color::parse("#0000ff".to_string()).unwrap()
                ),
                Tag::new(
                    "climbing".to_string(),
                    Color::parse("#ff0000".to_string()).unwrap()
                )
            ]
        )
    }
}
