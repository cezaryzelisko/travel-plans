use uuid::Uuid;

use crate::{
    domain::{color::Color, tag::Tag, tag_label::TagLabel},
    repositories::repository_error::RepositoryError,
};

pub struct TagRow {
    pub id: Uuid,
    pub label: String,
    pub color: String,
}

impl TryFrom<TagRow> for Tag {
    type Error = RepositoryError;

    fn try_from(value: TagRow) -> Result<Self, Self::Error> {
        Ok(Tag::new(
            value.id,
            TagLabel::parse(value.label).map_err(|e| RepositoryError::CorruptedData(e.into()))?,
            Color::parse(value.color).map_err(|e| RepositoryError::CorruptedData(e.into()))?,
        ))
    }
}
