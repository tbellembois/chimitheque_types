#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::too_many_lines
    )]

    use crate::permission::*;
    use crate::test_helpers::{
        assert_serde_rejects_missing, assert_serde_round_trip, assert_validation_error,
    };
    use serde_json::json;

    const NAMES: [(PermissionName, &str); 2] =
        [(PermissionName::Read, "r"), (PermissionName::Write, "w")];

    const ITEMS: [(PermissionItem, &str); 3] = [
        (PermissionItem::Products, "products"),
        (PermissionItem::RestrictedProducts, "rproducts"),
        (PermissionItem::Storages, "storages"),
    ];

    const PROTECTED_ITEMS: [(ProtectedItem, &str); 8] = [
        (ProtectedItem::Products, "products"),
        (ProtectedItem::Storages, "storages"),
        (ProtectedItem::StoreLocations, "store_locations"),
        (ProtectedItem::People, "people"),
        (ProtectedItem::Entities, "entities"),
        (ProtectedItem::Bookmarks, "bookmarks"),
        (ProtectedItem::Borrows, "borrows"),
        (ProtectedItem::Stocks, "stocks"),
    ];

    fn sample() -> serde_json::Value {
        json!({
            "person": {
                "person_id": 1,
                "person_email": "chemist@example.com",
                "entities": null,
                "managed_entities": null,
                "permissions": null,
                "is_admin": false
            },
            "permission_name": "w",
            "permission_item": "storages",
            "permission_entity": 2
        })
    }

    // Serialization and deserialization.

    #[test]
    fn test_serde() {
        let value = assert_serde_round_trip::<Permission>(&sample());
        assert_eq!(value.person.person_id, Some(1));
        assert_eq!(value.permission_name, PermissionName::Write);
        assert_eq!(value.permission_item, PermissionItem::Storages);
        assert_eq!(value.permission_entity, Some(2));

        for (name, text) in NAMES {
            assert_eq!(serde_json::to_value(name).unwrap(), json!(text));
            assert_eq!(
                serde_json::from_value::<PermissionName>(json!(text)).unwrap(),
                name
            );
        }
        for (item, text) in ITEMS {
            assert_eq!(serde_json::to_value(&item).unwrap(), json!(text));
            assert_eq!(
                serde_json::from_value::<PermissionItem>(json!(text)).unwrap(),
                item
            );
        }
        for (item, text) in PROTECTED_ITEMS {
            assert_eq!(serde_json::to_value(item).unwrap(), json!(text));
            assert_eq!(
                serde_json::from_value::<ProtectedItem>(json!(text)).unwrap(),
                item
            );
        }
    }

    #[test]
    fn test_serde_optional_fields() {
        let mut json = sample();
        json.as_object_mut().unwrap().remove("permission_entity");
        let value: Permission = serde_json::from_value(json).unwrap();
        assert_eq!(value.permission_entity, None);
    }

    #[test]
    fn test_serde_rejects_missing_required_fields() {
        assert_serde_rejects_missing::<Permission>(
            &sample(),
            &["person", "permission_name", "permission_item"],
        );
    }

    #[test]
    fn test_serde_rejects_invalid() {
        for text in ["", "read", "R", "none", "n", "b", "all"] {
            assert!(serde_json::from_value::<PermissionName>(json!(text)).is_err());
        }
        for text in [
            "",
            "product",
            "rproduct",
            "Store_locations",
            "all",
            "entities",
            "store_locations",
        ] {
            assert!(serde_json::from_value::<PermissionItem>(json!(text)).is_err());
        }
        for text in [
            "",
            "product",
            "rproducts",
            "person",
            "all",
            "exportproducts",
        ] {
            assert!(serde_json::from_value::<ProtectedItem>(json!(text)).is_err());
        }
    }

    // validate.

    #[test]
    fn test_validate() {
        use PermissionItem::{Products, RestrictedProducts, Storages};
        use PermissionName::{Read, Write};

        let permission = |name, item, entity| Permission {
            permission_name: name,
            permission_item: item,
            permission_entity: entity,
            ..Default::default()
        };

        // r or w on the storages of an entity, w on the products, r on the
        // restricted products: the products do not belong to an entity.
        for (name, item, entity) in [
            (Read, Storages, Some(1)),
            (Write, Storages, Some(1)),
            (Write, Products, None),
            (Read, RestrictedProducts, None),
        ] {
            assert!(
                permission(name, item.clone(), entity).validate().is_ok(),
                "{name:?} {item:?} {entity:?}"
            );
        }
        for (name, item, entity) in [
            (Read, Storages, None),
            (Write, Storages, None),
            (Read, Products, None),
            (Write, Products, Some(1)),
            (Write, RestrictedProducts, None),
            (Read, RestrictedProducts, Some(1)),
        ] {
            assert_validation_error(
                permission(name, item.clone(), entity).validate(),
                "permissions",
            );
        }
    }

    // Other functions.

    #[test]
    fn test_default() {
        assert_eq!(PermissionName::default(), PermissionName::Read);
        assert_eq!(PermissionItem::default(), PermissionItem::Products);
    }

    #[test]
    fn test_display_and_from_str() {
        for (name, text) in NAMES {
            assert_eq!(name.to_string(), text);
            assert_eq!(text.parse::<PermissionName>().unwrap(), name);
        }
        for (item, text) in ITEMS {
            assert_eq!(item.to_string(), text);
            assert_eq!(text.parse::<PermissionItem>().unwrap(), item);
        }
        for (item, text) in PROTECTED_ITEMS {
            assert_eq!(item.to_string(), text);
            assert_eq!(text.parse::<ProtectedItem>().unwrap(), item);
        }
    }

    #[test]
    fn test_from_str_rejects_invalid() {
        for input in [
            "invalid", "123", "", "a", "read", "write", "borrow", "none", "All", "Read", "Write",
            "Borrow", "n", "b", "all",
        ] {
            assert!(input.parse::<PermissionName>().is_err(), "{input}");
        }
        for input in [
            "invalid",
            "123",
            "",
            "a",
            "allitems",
            "all",
            "entities",
            "store_locations",
            "entity",
            "product",
            "storagess",
            "rproduct",
        ] {
            assert!(input.parse::<PermissionItem>().is_err(), "{input}");
        }
    }
}
