#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::too_many_lines
    )]

    use crate::error::ValidationError;
    use crate::productmolecularweight::*;
    use crate::test_helpers::assert_validation_error;

    #[test]
    fn test_sanitize_and_validate() {
        sanitize_and_validate(None).unwrap();
        sanitize_and_validate(Some(18.015)).unwrap();

        let error =
            assert_validation_error(sanitize_and_validate(Some(0.0)), "product_molecular_weight");
        assert!(
            matches!(
                error,
                ValidationError::OutOfRange {
                    expected: "greater than 0",
                    ..
                }
            ),
            "{error:?}"
        );
    }
}
