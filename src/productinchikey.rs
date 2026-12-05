//! Sanitization and validation of the `product_inchikey` field of a product.

use chimitheque_utils::inchi::is_inchikey;
use chimitheque_utils::string::clean_optional_text;

use crate::error::ValidationError;

/// Cleans the optional `product_inchikey` in place, an empty value becoming `None`, and
/// checks that a set value is an `InChIKey`.
pub fn sanitize_and_validate(value: &mut Option<String>) -> Result<(), ValidationError> {
    clean_optional_text(value);
    if let Some(text) = value.as_deref()
        && !is_inchikey(text)
    {
        return Err(ValidationError::InvalidFormat {
            field: "product_inchikey",
            expected: "a valid InChIKey",
        });
    }
    Ok(())
}

#[cfg(test)]
#[path = "productinchikey_tests.rs"]
mod productinchikey_tests;
