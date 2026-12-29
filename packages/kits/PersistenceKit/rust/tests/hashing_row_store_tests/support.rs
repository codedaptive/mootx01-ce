//! Setup for the hash-on-write tests: the test hash, parent chains and the hashable schema.

use super::*;

/// Creates a deterministic ContentHash for testing.
pub(super) fn test_hash(_table: &str, row_key: uuid::Uuid, _values: &BTreeMap<String, TypedValue>) -> ContentHash {
    let uuid_bytes = row_key.as_bytes();
    let mut bytes = [0u8; 32];
    for i in 0..32 {
        bytes[i] = uuid_bytes[i % 16];
    }
    ContentHash::new(bytes)
}

pub(super) fn fixed_parent_ids() -> (uuid::Uuid, uuid::Uuid) {
    (
        uuid::Uuid::parse_str("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa").unwrap(),
        uuid::Uuid::parse_str("bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb").unwrap(),
    )
}

pub(super) fn test_parent_chain(_table: &str, _row_key: uuid::Uuid) -> Option<(uuid::Uuid, uuid::Uuid)> {
    Some(fixed_parent_ids())
}

pub(super) fn no_parent_chain(_table: &str, _row_key: uuid::Uuid) -> Option<(uuid::Uuid, uuid::Uuid)> {
    None
}

pub(super) fn make_storage() -> InMemoryStorage {
    InMemoryStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::InMemory,
    ))
}

pub(super) fn open_hashable_schema(storage: &InMemoryStorage) {
    let schema = SchemaDeclaration::new(
        "HashTest",
        1,
        vec![
            TableDeclaration::new(
                "hashable_items",
                vec![
                    ColumnDeclaration::uuid("id"),
                    ColumnDeclaration::text("content"),
                    ColumnDeclaration::blob("content_hash").nullable(),
                ],
                vec!["id".to_string()],
            ).hashable(),
            TableDeclaration::new(
                "plain_items",
                vec![
                    ColumnDeclaration::uuid("id"),
                    ColumnDeclaration::text("content"),
                ],
                vec!["id".to_string()],
            ),
        ],
    );
    storage.open(&schema).unwrap();
}
