// codechi:test rit
//! A UUID-typed id stays readable on InMemory.

use std::collections::BTreeMap;

use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};
use uuid::Uuid;

use super::support::{VECTOR_UPPER, Backend, lookup, plant_content};

// MARK: - 16. UUID-typed id on InMemory

/// A drawer whose id is a native UUID value on InMemory is readable by its uppercase text.
/// InMemory permits that value in the TEXT-declared column, so the shared row selector must
/// accept it as the backend's predicate evaluator does.
#[test]
fn uuid_typed_inmemory_drawer_remains_readable() {
    let h = lookup(Backend::InMemory);
    plant_content(&h, VECTOR_UPPER, "typed id");
    let typed = Uuid::parse_str(VECTOR_UPPER).expect("the vector is a UUID");
    let retyped = h.storage.row_store().update(
        "drawers",
        BTreeMap::from([("id".to_string(), TypedValue::Uuid(typed))]),
        &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(VECTOR_UPPER.to_string())),
    );
    assert!(retyped.is_ok(), "the id is retyped to a UUID value on InMemory");
    let found = h.store.get_drawer(VECTOR_UPPER).ok().flatten();
    assert_eq!(found.as_ref().map(|d| d.content.as_str()), Some("typed id"),
               "the uppercase text reads the UUID-typed row");
    assert_eq!(found.as_ref().and_then(|d| Uuid::parse_str(&d.id).ok()), Some(typed),
               "the id names the same UUID");
}
