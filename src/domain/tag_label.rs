use crate::domain::label::{LabelError, parse_label};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct TagLabel(String);

impl TagLabel {
    const MAX_LENGTH: usize = 100;

    pub fn parse(label: String) -> Result<Self, LabelError> {
        let label = parse_label(label, Self::MAX_LENGTH, true)?;

        Ok(Self(label))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_tag_label_lowercase() {
        let label = TagLabel::parse("Beach".to_string()).unwrap();
        assert_eq!(label.as_str(), "beach")
    }
}
