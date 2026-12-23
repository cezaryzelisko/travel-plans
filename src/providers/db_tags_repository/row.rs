use uuid::Uuid;

use crate::domain::{
    color::{Color, ColorError},
    tag::Tag,
};

pub struct TagRow {
    pub id: Uuid,
    pub label: String,
    pub color: String,
}

impl TryFrom<TagRow> for Tag {
    type Error = ColorError;

    fn try_from(value: TagRow) -> Result<Self, Self::Error> {
        Ok(Tag::new(value.id, value.label, Color::parse(value.color)?))
    }
}
