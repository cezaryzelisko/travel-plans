use uuid::Uuid;

use crate::domain::color::Color;

#[derive(Debug, Clone, PartialEq)]
pub struct Tag {
    pub id: Uuid,
    pub label: String,
    pub color: Color,
}

impl Tag {
    pub fn new(id: Uuid, label: String, color: Color) -> Self {
        Self { id, label, color }
    }
}
