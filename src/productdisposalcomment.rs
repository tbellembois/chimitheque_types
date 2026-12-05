//! Sanitization and validation of the `product_disposal_comment` field of a product.

use chimitheque_utils::string::clean_optional_text;

use crate::error::ValidationError;

/// Cleans the optional `product_disposal_comment` (disposal comment) in place, an empty value becoming
/// `None`. Any text is valid: it returns a `Result` like the other product
/// fields.
pub fn sanitize_and_validate(value: &mut Option<String>) -> Result<(), ValidationError> {
    clean_optional_text(value);
    Ok(())
}

#[cfg(test)]
#[path = "productdisposalcomment_tests.rs"]
mod productdisposalcomment_tests;
