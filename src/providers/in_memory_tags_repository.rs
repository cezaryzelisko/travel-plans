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
                (beach.label.clone(), beach),
                (climbing.label.clone(), climbing),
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
