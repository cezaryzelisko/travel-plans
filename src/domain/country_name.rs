use std::fmt::Display;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountryName(String);

impl CountryName {
    const MAX_LENGTH: usize = 100;

    pub fn parse(name: String) -> Result<Self, CountryNameError> {
        let trimmed_name = name.trim();

        if trimmed_name.is_empty() || trimmed_name.chars().count() > Self::MAX_LENGTH {
            return Err(CountryNameError::InvalidFormat);
        }

        Ok(Self(trimmed_name.to_string()))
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

#[derive(Debug, thiserror::Error)]
pub enum CountryNameError {
    #[error(
        "provided country name has invalid format, it cannot be empty or exceed 100 characters"
    )]
    InvalidFormat,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_country_name() {
        let country_name_result = CountryName::parse("".to_string());
        assert!(matches!(
            country_name_result,
            Err(CountryNameError::InvalidFormat)
        ))
    }

    #[test]
    fn rejects_whitespace_only_country_name() {
        let country_name_result = CountryName::parse("    ".to_string());
        assert!(matches!(
            country_name_result,
            Err(CountryNameError::InvalidFormat)
        ))
    }

    #[test]
    fn rejects_more_than_100_characters() {
        let country_name_result = CountryName::parse("a".repeat(CountryName::MAX_LENGTH + 1));
        assert!(matches!(
            country_name_result,
            Err(CountryNameError::InvalidFormat)
        ))
    }

    #[test]
    fn accepts_name_with_exactly_100_characters() {
        let country_name_result = CountryName::parse("a".repeat(CountryName::MAX_LENGTH));
        assert!(country_name_result.is_ok())
    }

    #[test]
    fn accepts_name_with_exactly_100_non_ascii_characters() {
        let country_name_result = CountryName::parse("ą".repeat(CountryName::MAX_LENGTH));
        assert!(country_name_result.is_ok())
    }

    #[test]
    fn accepts_valid_country_name() {
        let country_name = CountryName::parse("Poland".to_string());
        assert!(country_name.is_ok())
    }

    #[test]
    fn trims_country_name() {
        let country_name = CountryName::parse(" Poland ".to_string()).unwrap();
        assert_eq!(country_name.to_string(), "Poland".to_string())
    }
}
