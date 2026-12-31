use uuid::Uuid;

use crate::domain::{color::Color, tag_label::TagLabel};

#[derive(Debug, Clone, PartialEq)]
pub struct Tag {
    pub id: Uuid,
    pub label: TagLabel,
    pub color: Color,
}

impl Tag {
    pub fn new(id: Uuid, label: TagLabel, color: Color) -> Self {
        Self { id, label, color }
    }
}
