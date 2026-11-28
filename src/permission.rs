use crate::{
    error::{ParseError, ValidationError},
    person::Person,
};
use serde::{Deserialize, Serialize};
use std::{
    fmt::{Display, Formatter},
    str::FromStr,
};

/// What a permission allows on an item: `w` includes `r`.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, Copy, Clone, Default)]
pub enum PermissionName {
    /// Read access (`r`).
    #[default]
    #[serde(rename = "r")]
    Read,
    /// Read and write access (`w`).
    #[serde(rename = "w")]
    Write,
}

impl Display for PermissionName {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        match self {
            PermissionName::Read => write!(f, "r"),
            PermissionName::Write => write!(f, "w"),
        }
    }
}

impl FromStr for PermissionName {
    type Err = ParseError;

    fn from_str(input: &str) -> Result<PermissionName, Self::Err> {
        match input {
            "r" => Ok(PermissionName::Read),
            "w" => Ok(PermissionName::Write),
            _ => Err(ParseError::ParsePermissionNameError(input.to_string())),
        }
    }
}

/// What a permission applies to.
///
/// Only `products`, `rproducts` and `storages` can be saved (see
/// [`Permission::validate`]). `entities` and `store_locations` are used by the
/// frontend to ask the backend for its permissions with fake HTTP requests,
/// e.g. `/f/store_locations/1`: they are given by the roles, admin and manager,
/// not by permissions.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, Clone, Default)]
pub enum PermissionItem {
    /// Entities (`entities`).
    #[serde(rename = "entities")]
    Entities,
    /// Products (`products`).
    #[default]
    #[serde(rename = "products")]
    Products,
    /// Restricted products (`rproducts`).
    #[serde(rename = "rproducts")]
    RestrictedProducts,
    /// Storages (`storages`).
    #[serde(rename = "storages")]
    Storages,
    /// Store locations (`store_locations`).
    #[serde(rename = "store_locations")]
    StoreLocations,
}

impl Display for PermissionItem {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        match self {
            PermissionItem::Entities => write!(f, "entities"),
            PermissionItem::Products => write!(f, "products"),
            PermissionItem::RestrictedProducts => write!(f, "rproducts"),
            PermissionItem::Storages => write!(f, "storages"),
            PermissionItem::StoreLocations => write!(f, "store_locations"),
        }
    }
}

impl FromStr for PermissionItem {
    type Err = ParseError;

    fn from_str(input: &str) -> Result<PermissionItem, Self::Err> {
        match input {
            "entities" => Ok(PermissionItem::Entities),
            "products" => Ok(PermissionItem::Products),
            "rproducts" => Ok(PermissionItem::RestrictedProducts),
            "storages" => Ok(PermissionItem::Storages),
            "store_locations" => Ok(PermissionItem::StoreLocations),
            _ => Err(ParseError::ParsePermissionItemError(input.to_string())),
        }
    }
}

/// A permission of a regular person: admins and managers have none, their
/// rights come from their role.
#[derive(Debug, PartialEq, Serialize, Deserialize, Clone, Default)]
pub struct Permission {
    /// Person the permission is granted to.
    pub person: Person,
    /// What the permission allows.
    pub permission_name: PermissionName,
    /// What the permission applies to.
    pub permission_item: PermissionItem,
    /// Entity of a `storages` permission; `None` for the products, which do
    /// not belong to an entity.
    pub permission_entity: Option<u64>,
}

impl Permission {
    /// Checks that the permission can be saved:
    ///
    /// - `r` or `w` on the `storages` of an entity;
    /// - `w` on the `products`, on no entity;
    /// - `r` on the `rproducts` (reading the restricted products), on no entity.
    ///
    /// # Errors
    ///
    /// Returns `ValidationError::InvalidFormat` on the `permissions` field.
    pub fn validate(&self) -> Result<(), ValidationError> {
        let valid = match self.permission_item {
            PermissionItem::Storages => self.permission_entity.is_some(),
            PermissionItem::Products => {
                self.permission_name == PermissionName::Write && self.permission_entity.is_none()
            }
            PermissionItem::RestrictedProducts => {
                self.permission_name == PermissionName::Read && self.permission_entity.is_none()
            }
            PermissionItem::Entities | PermissionItem::StoreLocations => false,
        };
        if valid {
            Ok(())
        } else {
            Err(ValidationError::InvalidFormat {
                field: "permissions",
                expected: "r or w on the storages of an entity, w on the products, or r on the rproducts",
            })
        }
    }
}

#[cfg(test)]
#[path = "permission_tests.rs"]
mod permission_tests;
