use uuid::Uuid;

use crate::{
    domain::{
        color::Color, country::Country, country_code::CountryCode, country_name::CountryName,
        tag::Tag, tag_label::TagLabel,
    },
    repositories::repository_error::RepositoryError,
};

pub struct CountryRow {
    pub name: String,
    pub code: String,
    pub is_visited: bool,
}

impl TryFrom<CountryRow> for Country {
    type Error = RepositoryError;

    fn try_from(value: CountryRow) -> Result<Self, Self::Error> {
        Ok(Country::new(
            CountryName::parse(value.name).map_err(|e| RepositoryError::CorruptedData(e.into()))?,
            CountryCode::parse(value.code).map_err(|e| RepositoryError::CorruptedData(e.into()))?,
        )
        .with_is_visited(value.is_visited))
    }
}

pub struct CountryTagRow {
    pub country_code: String,
    pub id: Uuid,
    pub label: String,
    pub color: String,
}

impl TryFrom<CountryTagRow> for Tag {
    type Error = RepositoryError;

    fn try_from(value: CountryTagRow) -> Result<Self, Self::Error> {
        Ok(Tag::new(
            value.id,
            TagLabel::parse(value.label).map_err(|e| RepositoryError::CorruptedData(e.into()))?,
            Color::parse(value.color).map_err(|e| RepositoryError::CorruptedData(e.into()))?,
        ))
    }
}
