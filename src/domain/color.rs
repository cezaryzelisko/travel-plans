use std::{fmt::Display, sync::LazyLock};

use regex::Regex;

#[derive(Debug, Clone)]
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
