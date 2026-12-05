#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::too_many_lines
    )]

    use crate::error::ValidationError;
    use crate::producttemperature::*;
    use crate::test_helpers::assert_validation_error;

    #[test]
    fn test_sanitize_and_validate() {
        sanitize_and_validate(None).unwrap();
        sanitize_and_validate(Some(-20.0)).unwrap();

        let error =
            assert_validation_error(sanitize_and_validate(Some(f64::NAN)), "product_temperature");
        assert!(
            matches!(
                error,
                ValidationError::OutOfRange {
                    expected: "a finite number",
                    ..
                }
            ),
            "{error:?}"
        );
    }
}
