#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::too_many_lines
    )]

    use crate::error::ValidationError;
    use crate::productinchikey::*;
    use crate::test_helpers::assert_validation_error;

    #[test]
    fn test_sanitize_and_validate_empty() {
        for mut value in [None, Some(String::new()), Some("   ".to_string())] {
            sanitize_and_validate(&mut value).unwrap();
            assert_eq!(value, None);
        }
    }

    #[test]
    fn test_sanitize_and_validate_valid() {
        let mut value = Some(" LFQSCWFLJHTTHZ-UHFFFAOYSA-N ".to_string());
        sanitize_and_validate(&mut value).unwrap();
        assert_eq!(value.as_deref(), Some("LFQSCWFLJHTTHZ-UHFFFAOYSA-N"));
    }

    #[test]
    fn test_sanitize_and_validate_invalid() {
        let mut value = Some("LFQSCWFLJHTTHZ".to_string());
        let error = assert_validation_error(sanitize_and_validate(&mut value), "product_inchikey");
        assert!(
            matches!(error, ValidationError::InvalidFormat { .. }),
            "{error:?}"
        );
    }
}
