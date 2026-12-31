pub fn parse_label(
    label: String,
    max_length: usize,
    to_lowercase: bool,
) -> Result<String, LabelError> {
    let mut parsed_label = label.trim().to_string();

    if to_lowercase {
        parsed_label = parsed_label.to_lowercase();
    }

    if parsed_label.is_empty() || parsed_label.chars().count() > max_length {
        return Err(LabelError::InvalidFormat(max_length));
    }

    Ok(parsed_label)
}

#[derive(Debug, thiserror::Error)]
pub enum LabelError {
    #[error("provided text has invalid format, it cannot be empty or exceed {0} characters")]
    InvalidFormat(usize),
}

#[cfg(test)]
mod tests {
    use super::*;
    const MAX_LENGTH: usize = 100;

    #[test]
    fn rejects_empty_label() {
        let label_result = parse_label("".to_string(), MAX_LENGTH, false);
        assert!(matches!(label_result, Err(LabelError::InvalidFormat(_))))
    }

    #[test]
    fn rejects_whitespace_only_label() {
        let label_result = parse_label("    ".to_string(), MAX_LENGTH, false);
        assert!(matches!(label_result, Err(LabelError::InvalidFormat(_))))
    }

    #[test]
    fn rejects_more_than_max_length_characters() {
        let label_result = parse_label("a".repeat(MAX_LENGTH + 1), MAX_LENGTH, false);
        assert!(matches!(label_result, Err(LabelError::InvalidFormat(_))))
    }

    #[test]
    fn accepts_label_with_exactly_max_length_characters() {
        let label_result = parse_label("a".repeat(MAX_LENGTH), MAX_LENGTH, false);
        assert!(label_result.is_ok())
    }

    #[test]
    fn accepts_label_with_exactly_max_length_non_ascii_characters() {
        let label_result = parse_label("ą".repeat(MAX_LENGTH), MAX_LENGTH, false);
        assert!(label_result.is_ok())
    }

    #[test]
    fn accepts_valid_label() {
        let label = parse_label("Poland".to_string(), MAX_LENGTH, false);
        assert!(label.is_ok())
    }

    #[test]
    fn trims_label() {
        let label = parse_label(" Poland ".to_string(), MAX_LENGTH, false).unwrap();
        assert_eq!(label.to_string(), "Poland".to_string())
    }

    #[test]
    fn converts_label_to_lowercase_if_option_is_specified() {
        let label = parse_label("Poland".to_string(), MAX_LENGTH, true).unwrap();
        assert_eq!(label.to_string(), "poland".to_string())
    }
}
