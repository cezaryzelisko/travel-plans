use std::{fmt::Display, sync::LazyLock};

use regex::Regex;

#[derive(Debug, Clone, PartialEq)]
pub struct Color(String);

static HEX_COLOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^#([a-f0-9]{3}|[a-f0-9]{6})$").expect("valid hex color regex"));

impl Color {
    pub fn parse(mut color: String) -> Result<Self, ColorError> {
        color.make_ascii_lowercase();

        if !HEX_COLOR.is_match(&color) {
            return Err(ColorError::InvalidFormat);
        }

        Ok(Self(color))
    }
}

impl Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&self.0, f)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ColorError {
    #[error("color has to be a valid hex color: '#' followed by 3 or 6 hex digits")]
    InvalidFormat,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_color_shorter_than_lower_bound() {
        let color = Color::parse("#ab".to_string());
        assert!(color.is_err())
    }

    #[test]
    fn rejects_color_between_bounds() {
        let color = Color::parse("#abcd".to_string());
        assert!(color.is_err())
    }

    #[test]
    fn rejects_color_longer_than_upper_bound() {
        let color = Color::parse("#123456789".to_string());
        assert!(color.is_err())
    }

    #[test]
    fn rejects_3_chars_color_without_hash_symbol() {
        let color = Color::parse("123".to_string());
        assert!(color.is_err())
    }

    #[test]
    fn rejects_6_chars_color_without_hash_symbol() {
        let color = Color::parse("123abc".to_string());
        assert!(color.is_err())
    }
    #[test]
    fn rejects_wrong_text() {
        let color = Color::parse("a#123".to_string());
        assert!(color.is_err())
    }

    #[test]
    fn rejects_color_with_non_hex_chars() {
        let color = Color::parse("#zzz".to_string());
        assert!(color.is_err())
    }

    #[test]
    fn accepts_valid_3_chars_color() {
        let color = Color::parse("#123".to_string());
        assert!(color.is_ok())
    }

    #[test]
    fn accepts_valid_6_chars_color() {
        let color = Color::parse("#123abc".to_string());
        assert!(color.is_ok())
    }

    #[test]
    fn accepts_valid_6_chars_color_and_store_lowercase() {
        let color = Color::parse("#123ABC".to_string()).unwrap();
        assert_eq!(color.0, "#123abc")
    }
}
