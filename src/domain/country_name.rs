use std::fmt::Display;

use crate::domain::label::{LabelError, parse_label};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountryName(String);

impl CountryName {
    const MAX_LENGTH: usize = 100;

    pub fn parse(name: String) -> Result<Self, LabelError> {
        let name = parse_label(name, Self::MAX_LENGTH, false)?;

        Ok(Self(name))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Display for CountryName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&self.0, f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_country_name_in_original_case() {
        let label = CountryName::parse("Poland".to_string()).unwrap();
        assert_eq!(label.as_str(), "Poland")
    }
}
