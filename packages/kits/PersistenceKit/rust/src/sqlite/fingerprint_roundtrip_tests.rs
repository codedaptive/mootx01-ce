// codechi:test rit
//! Unit tests: Fingerprint and Array values round-trip.

use super::*;
use crate::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, SchemaDeclaration,
    Storage, StoragePredicate, TableDeclaration, TypedValue,
};
use substrate_types::fingerprint256::Fingerprint256;
use uuid::Uuid;

fn make_fp_storage() -> crate::test_scratch::Scratched<SqliteStorage> {
    let scratch = crate::test_scratch::ScratchDir::new("fp_rt");
    let path = scratch.path().join("estate.sqlite");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = SqliteStorage::new(config).expect("open sqlite");
    // A table with a uuid PK and a fingerprint column (declared so
    // read_value receives the ColumnType::Fingerprint hint).
    let schema = SchemaDeclaration::new(
        "fp-test",
        1,
        vec![TableDeclaration::new(
            "fps",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::fingerprint("fp"),
            ],
            vec!["id".to_string()],
        )],
    );
    storage.open(&schema).expect("open schema");
    crate::test_scratch::Scratched::new(storage, scratch)
}

// Inserting a Fingerprint256 does NOT write NULL — the row
// is readable and the column comes back as TypedValue::Fingerprint.
#[test]
fn pk_fp1_fingerprint_column_not_null() {
    let storage = make_fp_storage();
    let rs = Storage::row_store(&*storage);

    let row_id = Uuid::new_v4();
    let fp = Fingerprint256::new(1, 2, 3, 4);
    let mut row = std::collections::BTreeMap::new();
    row.insert("id".into(), TypedValue::Uuid(row_id));
    row.insert("fp".into(), TypedValue::Fingerprint(fp));
    rs.insert("fps", row).expect("insert");

    let pred = StoragePredicate::Eq(
        crate::Column::new("fps", "id"),
        TypedValue::Uuid(row_id),
    );
    let rows = rs.query("fps", Some(&pred), &[], None, None).expect("query");
    assert_eq!(rows.len(), 1, "row must be present");

    let col = rows[0].get("fp").expect("fp column must be present");
    assert!(
        matches!(col, TypedValue::Fingerprint(_)),
        "fp column must decode to TypedValue::Fingerprint, not NULL or Blob; got {:?}", col
    );
}

// A known-value Fingerprint256 survives insert → query byte-identical.
#[test]
fn pk_fp2_fingerprint_round_trips_byte_identical() {
    let storage = make_fp_storage();
    let rs = Storage::row_store(&*storage);

    let row_id = Uuid::new_v4();
    // Use non-trivial block values to expose byte-order bugs.
    let original = Fingerprint256::new(
        0xDEAD_BEEF_0000_0001,
        0x1234_5678_9ABC_DEF0,
        0xFFFF_FFFF_0000_0000,
        0x0000_0001_0000_0001,
    );
    let mut row = std::collections::BTreeMap::new();
    row.insert("id".into(), TypedValue::Uuid(row_id));
    row.insert("fp".into(), TypedValue::Fingerprint(original));
    rs.insert("fps", row).expect("insert");

    let pred = StoragePredicate::Eq(
        crate::Column::new("fps", "id"),
        TypedValue::Uuid(row_id),
    );
    let rows = rs.query("fps", Some(&pred), &[], None, None).expect("query");
    assert_eq!(rows.len(), 1);

    match rows[0].get("fp") {
        Some(TypedValue::Fingerprint(read_back)) => {
            assert_eq!(read_back.block0, original.block0, "block0 must round-trip");
            assert_eq!(read_back.block1, original.block1, "block1 must round-trip");
            assert_eq!(read_back.block2, original.block2, "block2 must round-trip");
            assert_eq!(read_back.block3, original.block3, "block3 must round-trip");
        }
        other => panic!("expected TypedValue::Fingerprint, got {:?}", other),
    }
}

// TypedValue::Array writes as a non-NULL JSON BLOB. ColumnType has no Array
// case, so the column is declared as Blob and the read side returns TypedValue::Blob.
#[test]
fn pk_fp3_array_writes_as_non_null_json_blob() {
    let scratch = crate::test_scratch::ScratchDir::new("array_rt");
    let path = scratch.path().join("estate.sqlite");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = SqliteStorage::new(config).expect("open sqlite");
    let schema = SchemaDeclaration::new(
        "arr-test",
        1,
        vec![TableDeclaration::new(
            "arr",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::blob("payload"), // no Array ColumnType; stored as blob
            ],
            vec!["id".to_string()],
        )],
    );
    storage.open(&schema).expect("open schema");

    let rs = Storage::row_store(&storage);
    let row_id = Uuid::new_v4();
    let array_val = TypedValue::Array(vec![
        TypedValue::Text("hello".into()),
        TypedValue::Int(42),
    ]);
    let mut row = std::collections::BTreeMap::new();
    row.insert("id".into(), TypedValue::Uuid(row_id));
    row.insert("payload".into(), array_val);
    rs.insert("arr", row).expect("insert array value must not return NULL error");

    let pred = StoragePredicate::Eq(
        crate::Column::new("arr", "id"),
        TypedValue::Uuid(row_id),
    );
    let rows = rs.query("arr", Some(&pred), &[], None, None).expect("query");
    assert_eq!(rows.len(), 1, "array row must be present (no NULL write)");

    // The payload comes back as Blob (no ColumnType::Array hint).
    let payload = rows[0].get("payload").expect("payload column must be present");
    match payload {
        TypedValue::Blob(bytes) => {
            // Verify the stored bytes are valid UTF-8 JSON starting with '['.
            let json = std::str::from_utf8(bytes).expect("array JSON must be valid UTF-8");
            assert!(
                json.starts_with('['),
                "array must serialize as JSON array; got: {}", json
            );
            assert!(
                json.contains(r#""type""#),
                "JSON must contain type fields; got: {}", json
            );
        }
        other => panic!("expected TypedValue::Blob (JSON array), got {:?}", other),
    }
}

// typed_value_array_to_json / base64_encode unit coverage.
#[test]
fn pk_fp4_array_json_format_matches_swift_contract() {
    // Verify the {type, value} JSON format.
    let values = vec![
        TypedValue::Text("world".into()),
        TypedValue::Int(-7),
        TypedValue::Bool(true),
    ];
    let bytes = typed_value_array_to_json(&values);
    let json = std::str::from_utf8(&bytes).expect("valid UTF-8");
    assert!(json.contains(r#""type":"text","value":"world""#), "text element: {}", json);
    assert!(json.contains(r#""type":"int","value":"-7""#), "int element: {}", json);
    assert!(json.contains(r#""type":"bool","value":"true""#), "bool element: {}", json);
}
