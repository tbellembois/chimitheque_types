//! Sanitization and validation of the `product_canonical_smiles` field of a product.

use chimitheque_utils::smiles::is_smiles;
use chimitheque_utils::string::clean_optional_text;

use crate::error::ValidationError;

/// Cleans the optional `product_canonical_smiles` in place, an empty value becoming `None`, and
/// checks that a set value is a SMILES.
pub fn sanitize_and_validate(value: &mut Option<String>) -> Result<(), ValidationError> {
    clean_optional_text(value);
    if let Some(text) = value.as_deref()
        && !is_smiles(text)
    {
        return Err(ValidationError::InvalidFormat {
            field: "product_canonical_smiles",
            expected: "a valid SMILES",
        });
    }
    Ok(())
}

#[cfg(test)]
#[path = "productcanonicalsmiles_tests.rs"]
mod productcanonicalsmiles_tests;
