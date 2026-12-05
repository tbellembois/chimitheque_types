//! Validation of the `product_concentration` field of a product.

use crate::error::ValidationError;
use crate::validation::check_non_negative_f64;

/// Checks that a set `product_concentration` (concentration) is 0 or more. A number needs no cleaning;
/// the name matches the other product fields.
pub fn sanitize_and_validate(value: Option<f64>) -> Result<(), ValidationError> {
    check_non_negative_f64(value, "product_concentration")
}

#[cfg(test)]
#[path = "productconcentration_tests.rs"]
mod productconcentration_tests;
