//! Validation of the `product_molecular_weight` field of a product.

use crate::error::ValidationError;
use crate::validation::check_positive_f64;

/// Checks that a set `product_molecular_weight` (molecular weight) is greater than 0. A number needs no cleaning;
/// the name matches the other product fields.
pub fn sanitize_and_validate(value: Option<f64>) -> Result<(), ValidationError> {
    check_positive_f64(value, "product_molecular_weight")
}

#[cfg(test)]
#[path = "productmolecularweight_tests.rs"]
mod productmolecularweight_tests;
