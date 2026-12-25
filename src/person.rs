use email_address::{EmailAddress, Options};
use serde::{Deserialize, Serialize};
use std::fmt;

use crate::entity::Entity;
use crate::error::ValidationError;
use crate::permission::{Permission, PermissionName};

/// Represents a person in the system with their unique identifier and email.
/// Contains computed fields that are populated during selection but not stored in the database.

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct Person {
    /// Unique identifier for the person (None if not yet persisted)
    pub person_id: Option<u64>,
    /// Bare mailbox address; explicitly normalized by `Self::sanitize_and_validate`.
    pub person_email: String,

    // Computed fields on select, not in DB.
    /// List of entities this person has access to
    pub entities: Option<Vec<Entity>>,
    /// List of entities this person manages
    pub managed_entities: Option<Vec<Entity>>,
    /// List of permissions this person has
    pub permissions: Option<Vec<Permission>>,
    #[serde(default)]
    /// Flag indicating if this person is an administrator
    pub is_admin: bool,
}

impl PartialEq for Person {
    fn eq(&self, other: &Self) -> bool {
        self.person_id == other.person_id && self.person_email == other.person_email
    }
}

impl fmt::Display for Person {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Person {{ person_id: {:?}, person_email: {} }}",
            self.person_id, self.person_email
        )
    }
}

impl Person {
    /// Validates a bare mailbox address and applies the account email policy.
    ///
    /// Trims surrounding whitespace and lowercases the entire address, including
    /// the local part, as an application-level account identity policy. Plus tags,
    /// quotes, and quoted whitespace are preserved. Display names and angle-bracket
    /// wrappers are rejected. Single-label domains and domain literals remain
    /// supported. No IDNA conversion or provider-specific alias normalization is
    /// performed.
    ///
    /// # Errors
    ///
    /// Validates each permission (see [`Permission::validate`]), and keeps one
    /// permission per item and entity: `w` includes `r`. Keeps one membership
    /// per entity.
    ///
    /// # Errors
    ///
    /// Returns `ValidationError::InvalidEmail`, wrapping the email parser's error,
    /// for invalid or unsupported mailbox syntax, or
    /// `ValidationError::InvalidFormat` on the `permissions` field for a
    /// permission that can not be saved.
    /// The original email is left unchanged on failure.
    pub fn sanitize_and_validate(&mut self) -> Result<(), ValidationError> {
        // Lowercase local parts deliberately, but do not collapse quoted whitespace.
        // Validate the normalized candidate before replacing the original value.
        let normalized = self.person_email.trim().to_lowercase();
        EmailAddress::parse_with_options(
            &normalized,
            // Built from the defaults: the fields added by new versions of
            // email_address keep their default value.
            Options::default()
                .with_no_minimum_sub_domains()
                .with_domain_literal()
                .without_display_text(),
        )
        .map_err(ValidationError::InvalidEmail)?;

        if let Some(permissions) = &mut self.permissions {
            for permission in permissions.iter() {
                permission.validate()?;
            }
            // One permission per item and entity, `w` first: `w` includes `r`.
            permissions.sort_by_key(|permission| {
                (
                    permission.permission_item.to_string(),
                    permission.permission_entity,
                    permission.permission_name != PermissionName::Write,
                )
            });
            permissions.dedup_by(|a, b| {
                a.permission_item == b.permission_item && a.permission_entity == b.permission_entity
            });
        }

        // One membership per entity.
        if let Some(entities) = &mut self.entities {
            let mut entity_ids = std::collections::HashSet::new();
            entities.retain(|entity| entity.entity_id.is_none_or(|id| entity_ids.insert(id)));
        }

        self.person_email = normalized;
        Ok(())
    }
}

#[cfg(test)]
#[path = "person_tests.rs"]
mod person_tests;
