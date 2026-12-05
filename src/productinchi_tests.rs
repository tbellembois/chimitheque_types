#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::too_many_lines
    )]

    use crate::error::ValidationError;
    use crate::productinchi::*;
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
        let mut value = Some(" InChI=1S/C2H6O/c1-2-3/h3H,2H2,1H3 ".to_string());
        sanitize_and_validate(&mut value).unwrap();
        assert_eq!(value.as_deref(), Some("InChI=1S/C2H6O/c1-2-3/h3H,2H2,1H3"));
    }

    #[test]
    fn test_sanitize_and_validate_invalid() {
        let mut value = Some("C2H6O".to_string());
        let error = assert_validation_error(sanitize_and_validate(&mut value), "product_inchi");
        assert!(
            matches!(error, ValidationError::InvalidFormat { .. }),
            "{error:?}"
        );
    }
}
