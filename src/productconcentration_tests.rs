#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::too_many_lines
    )]

    use crate::error::ValidationError;
    use crate::productconcentration::*;
    use crate::test_helpers::assert_validation_error;

    #[test]
    fn test_sanitize_and_validate() {
        sanitize_and_validate(None).unwrap();
        sanitize_and_validate(Some(0.0)).unwrap();

        let error =
            assert_validation_error(sanitize_and_validate(Some(-1.0)), "product_concentration");
        assert!(
            matches!(
                error,
                ValidationError::OutOfRange {
                    expected: "0 or more",
                    ..
                }
            ),
            "{error:?}"
        );
    }
}
