//! Validation of the `product_number_per_carton` field of a product.

use crate::error::ValidationError;
use crate::validation::check_positive_i64;

/// Checks that a set `product_number_per_carton` (number of products per carton) is greater than 0. A number needs no cleaning;
/// the name matches the other product fields.
pub fn sanitize_and_validate(value: Option<i64>) -> Result<(), ValidationError> {
    check_positive_i64(value, "product_number_per_carton")
}

#[cfg(test)]
#[path = "productnumberpercarton_tests.rs"]
mod productnumberpercarton_tests;
