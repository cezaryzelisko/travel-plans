use serde::Serialize;

use crate::domain::country::Country;

pub const EVENT_HEADER_NAME: &str = "HX-Trigger";

#[derive(Serialize)]
pub struct UpdatedCountriesDto {
    countries_updated: Vec<CountryEventDto>,
}

impl UpdatedCountriesDto {
    pub fn new(events: Vec<CountryEventDto>) -> Self {
        Self {
            countries_updated: events,
        }
    }
}

#[derive(Serialize)]
pub struct CountryEventDto {
    code: String,
    is_visited: bool,
}

impl From<&Country> for CountryEventDto {
    fn from(value: &Country) -> Self {
        Self {
            code: value.code.to_string(),
            is_visited: value.is_visited,
        }
    }
}

pub fn create_updated_countries_header(
    country: &Country,
) -> Result<[(&'static str, String); 1], serde_json::Error> {
    let value = serde_json::to_string(&UpdatedCountriesDto::new(vec![CountryEventDto::from(
        country,
    )]))?;

    Ok([(EVENT_HEADER_NAME, value)])
}
