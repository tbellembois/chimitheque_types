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

/// What a permission applies to: the items of the `permission` table.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, Clone, Default)]
pub enum PermissionItem {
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
}

impl Display for PermissionItem {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        match self {
            PermissionItem::Products => write!(f, "products"),
            PermissionItem::RestrictedProducts => write!(f, "rproducts"),
            PermissionItem::Storages => write!(f, "storages"),
        }
    }
}

impl FromStr for PermissionItem {
    type Err = ParseError;

    fn from_str(input: &str) -> Result<PermissionItem, Self::Err> {
        match input {
            "products" => Ok(PermissionItem::Products),
            "rproducts" => Ok(PermissionItem::RestrictedProducts),
            "storages" => Ok(PermissionItem::Storages),
            _ => Err(ParseError::ParsePermissionItemError(input.to_string())),
        }
    }
}

/// An item of the API whose requests are checked by the backend: the first
/// segment of the request path, e.g. `storages` for `/storages/12`.
///
/// The backend checks the requests on these items with its rules; the other
/// endpoints only require to be logged in. The frontend asks for its
/// permissions on them with fake requests, e.g. `GET /f/store_locations/1`.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, Clone, Copy)]
pub enum ProtectedItem {
    /// Products (`products`).
    #[serde(rename = "products")]
    Products,
    /// Storages (`storages`).
    #[serde(rename = "storages")]
    Storages,
    /// Store locations (`store_locations`).
    #[serde(rename = "store_locations")]
    StoreLocations,
    /// People (`people`).
    #[serde(rename = "people")]
    People,
    /// Entities (`entities`).
    #[serde(rename = "entities")]
    Entities,
    /// Product bookmarks (`bookmarks`).
    #[serde(rename = "bookmarks")]
    Bookmarks,
    /// Storage borrowings (`borrows`).
    #[serde(rename = "borrows")]
    Borrows,
    /// Product stocks (`stocks`).
    #[serde(rename = "stocks")]
    Stocks,
}

impl Display for ProtectedItem {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        match self {
            ProtectedItem::Products => write!(f, "products"),
            ProtectedItem::Storages => write!(f, "storages"),
            ProtectedItem::StoreLocations => write!(f, "store_locations"),
            ProtectedItem::People => write!(f, "people"),
            ProtectedItem::Entities => write!(f, "entities"),
            ProtectedItem::Bookmarks => write!(f, "bookmarks"),
            ProtectedItem::Borrows => write!(f, "borrows"),
            ProtectedItem::Stocks => write!(f, "stocks"),
        }
    }
}

impl FromStr for ProtectedItem {
    type Err = ParseError;

    fn from_str(input: &str) -> Result<ProtectedItem, Self::Err> {
        match input {
            "products" => Ok(ProtectedItem::Products),
            "storages" => Ok(ProtectedItem::Storages),
            "store_locations" => Ok(ProtectedItem::StoreLocations),
            "people" => Ok(ProtectedItem::People),
            "entities" => Ok(ProtectedItem::Entities),
            "bookmarks" => Ok(ProtectedItem::Bookmarks),
            "borrows" => Ok(ProtectedItem::Borrows),
            "stocks" => Ok(ProtectedItem::Stocks),
            _ => Err(ParseError::ParseProtectedItemError(input.to_string())),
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
