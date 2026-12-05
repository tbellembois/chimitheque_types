//! Validation of the `product_temperature` field of a product.

use crate::error::ValidationError;
use crate::validation::check_finite_f64;

/// Checks that a set `product_temperature` (temperature) is a finite number. A number needs no cleaning;
/// the name matches the other product fields.
pub fn sanitize_and_validate(value: Option<f64>) -> Result<(), ValidationError> {
    check_finite_f64(value, "product_temperature")
}

#[cfg(test)]
#[path = "producttemperature_tests.rs"]
mod producttemperature_tests;
