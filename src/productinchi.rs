//! Sanitization and validation of the `product_inchi` field of a product.

use chimitheque_utils::inchi::is_inchi;
use chimitheque_utils::string::clean_optional_text;

use crate::error::ValidationError;

/// Cleans the optional `product_inchi` in place, an empty value becoming `None`, and
/// checks that a set value is an `InChI`.
pub fn sanitize_and_validate(value: &mut Option<String>) -> Result<(), ValidationError> {
    clean_optional_text(value);
    if let Some(text) = value.as_deref()
        && !is_inchi(text)
    {
        return Err(ValidationError::InvalidFormat {
            field: "product_inchi",
            expected: "a valid InChI",
        });
    }
    Ok(())
}

#[cfg(test)]
#[path = "productinchi_tests.rs"]
mod productinchi_tests;
