// codechi:test rit
//! Canonical payload format convergence: every Rust-format row of
//! the shared vector `LocusKit/Tests/Conformance/canonical_payload_v1.json` is
//! rewritten to the vector's exact shared-format bytes; shared-format rows and
//! unreadable rows are left; a second pass changes nothing. Swift twin:
//! `CanonicalPayloadConvergenceTests`.
use std::collections::BTreeMap;
use std::sync::Arc;

use genius_locus_kit_migrations::{converge_canonical_payloads, CanonicalPayloadConvergenceReport};
use locus_kit::fact_enumeration::FactCanonicalValueStore;
use persistence_kit::{BackendConfiguration, Column, EstateConfiguration, SqliteStorage, Storage, StoragePredicate, TypedValue};
use serde::Deserialize;

#[derive(Deserialize)]
struct Vector { cases: Vec<Case> }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case { name: String, payload: String, legacy_rust: String }

fn vector() -> Vector {
    serde_json::from_str(include_str!("../../../../LocusKit/Tests/Conformance/canonical_payload_v1.json")).expect("shared vector")
}

// Per-test scratch directories removed on drop, pass or panic.
use crate::scratch;

/// A SQLite path in its own scratch directory; the directory, with the file's
/// `-wal` / `-shm` and every sibling the estate writes beside it, goes when
/// the value drops.
/// The last field is the guard: held for its drop, never read.
struct TempDb(std::path::PathBuf, #[allow(dead_code)] scratch::ScratchDir);
impl TempDb {
    fn new() -> Self { let dir = scratch::ScratchDir::new("canonical-payload-convergence"); Self(dir.join("estate.sqlite"), dir) }
}

fn storage(db: &TempDb) -> Arc<dyn Storage> {
    Arc::new(SqliteStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: db.0.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 })).unwrap())
}

/// A row exactly as an earlier build left it: the payload bytes and the
/// identity columns that build wrote beside them.
fn seed(storage: &Arc<dyn Storage>, fact_id: &str, payload: &[u8]) {
    let json: serde_json::Value = serde_json::from_slice(payload).unwrap_or_default();
    let text = |snake: &str, camel: &str| json.get(snake).or_else(|| json.get(camel)).and_then(|v| v.as_str()).unwrap_or("x").to_owned();
    let version = json.get("payload_version").or_else(|| json.get("payloadVersion")).and_then(|v| v.as_i64()).unwrap_or(1);
    storage.row_store().upsert("kg_fact_canonical_values", BTreeMap::from([
        ("fact_id".to_string(), TypedValue::Text(fact_id.into())),
        ("catalog_id".into(), TypedValue::Text(text("catalog_id", "catalogID"))),
        ("shape_id".into(), TypedValue::Text(text("shape_id", "shapeID"))),
        ("value_type".into(), TypedValue::Text(text("value_type", "valueType"))),
        ("normalized_value".into(), TypedValue::Text(text("normalized_value", "normalizedValue"))),
        ("temporal_precision".into(), json.get("temporal_precision").or_else(|| json.get("temporalPrecision"))
            .and_then(|v| v.as_str()).map(|v| TypedValue::Text(v.into())).unwrap_or(TypedValue::Null)),
        ("payload_version".into(), TypedValue::Int(version)),
        ("canonical_payload".into(), TypedValue::Json(payload.to_vec())),
    ]), &["fact_id".into()]).unwrap();
}

fn payloads(storage: &Arc<dyn Storage>) -> BTreeMap<String, String> {
    storage.row_store().query("kg_fact_canonical_values", None, &[], None, None).unwrap().into_iter().map(|row| {
        let Some(TypedValue::Text(id)) = row.get("fact_id") else { panic!("fact id") };
        let bytes = match row.get("canonical_payload") {
            Some(TypedValue::Json(bytes) | TypedValue::Blob(bytes)) => bytes.clone(),
            other => panic!("{id}: {other:?}"),
        };
        (id.clone(), String::from_utf8(bytes).unwrap())
    }).collect()
}

#[test]
fn rust_format_rows_become_the_vector_bytes_and_a_second_pass_changes_nothing() {
    let db = TempDb::new();
    let storage = storage(&db);
    storage.open(&FactCanonicalValueStore::schema_declaration()).unwrap();
    let vector = vector();
    for case in &vector.cases { seed(&storage, &format!("rust-{}", case.name), case.legacy_rust.as_bytes()); }
    // A row already in the shared format, and two rows in neither format.
    seed(&storage, "shared", vector.cases[2].payload.as_bytes());
    seed(&storage, "junk", b"{\"not\":\"a canonical value\"}");
    let bad_kind = vector.cases[0].legacy_rust.replace("\"assertion_kind\":\"asserted\"", "\"assertion_kind\":\"guessed\"");
    assert_ne!(bad_kind, vector.cases[0].legacy_rust);
    seed(&storage, "rust-bad-kind", bad_kind.as_bytes());
    let before = payloads(&storage);

    let report = converge_canonical_payloads(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap();
    assert_eq!(report, CanonicalPayloadConvergenceReport { examined: 15, rewritten: 12, current: 1, unreadable: 2 });
    let after = payloads(&storage);
    for case in &vector.cases {
        assert_eq!(after[&format!("rust-{}", case.name)], case.payload, "{}", case.name);
    }
    for kept in ["shared", "junk", "rust-bad-kind"] { assert_eq!(after[kept], before[kept], "{kept}"); }

    // Every converted row reads back through the product reader.
    let ids: Vec<String> = vector.cases.iter().map(|c| format!("rust-{}", c.name)).collect();
    let values = FactCanonicalValueStore::values(storage.row_store().as_ref(), &ids).unwrap();
    assert_eq!(values.len(), vector.cases.len());
    for case in &vector.cases {
        let expected = FactCanonicalValueStore::decode_payload(case.payload.as_bytes()).unwrap();
        assert_eq!(values[&format!("rust-{}", case.name)], expected, "{}", case.name);
    }

    // The rows the pass leaves are skipped by readers, never the upgrade error,
    // so a read that includes them succeeds after the pass.
    let left: Vec<String> = ["shared", "junk", "rust-bad-kind"].iter().map(|s| s.to_string()).collect();
    assert_eq!(FactCanonicalValueStore::values(storage.row_store().as_ref(), &left).unwrap().len(), 1, "only the shared row reads");

    let again = converge_canonical_payloads(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap();
    assert_eq!(again, CanonicalPayloadConvergenceReport { examined: 15, rewritten: 0, current: 13, unreadable: 2 });
    assert_eq!(payloads(&storage), after);
}

/// Identity columns are rewritten from the converted value, so a row keeps
/// passing the reader's cross-check against them.
#[test]
fn a_converted_row_keeps_its_identity_columns() {
    let db = TempDb::new();
    let storage = storage(&db);
    storage.open(&FactCanonicalValueStore::schema_declaration()).unwrap();
    let case = &vector().cases[2];
    seed(&storage, "dated", case.legacy_rust.as_bytes());
    let columns = |storage: &Arc<dyn Storage>| {
        let mut row = storage.row_store().query("kg_fact_canonical_values",
            Some(&StoragePredicate::Eq(Column::new("kg_fact_canonical_values", "fact_id"), TypedValue::Text("dated".into()))),
            &[], Some(1), None).unwrap().remove(0).values;
        row.remove("canonical_payload");
        row
    };
    let before = columns(&storage);
    converge_canonical_payloads(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap();
    assert_eq!(columns(&storage), before);
}

/// An estate that never registered the canonical-value table has nothing to do.
#[test]
fn an_estate_without_the_table_converges_nothing() {
    let db = TempDb::new();
    let storage = storage(&db);
    storage.open(&genius_locus_kit::hydration::composite_schema()).unwrap();
    assert_eq!(converge_canonical_payloads(storage, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap(), CanonicalPayloadConvergenceReport::default());
}

/// A Rust-format row whose identity columns disagree with its payload was
/// skipped by readers before the upgrade; the pass leaves it unchanged
/// (counted unreadable) rather than rewriting the columns to match, and
/// readers keep skipping it.
#[test]
fn a_row_whose_columns_disagree_is_left_alone() {
    let db = TempDb::new();
    let storage = storage(&db);
    storage.open(&FactCanonicalValueStore::schema_declaration()).unwrap();
    let case = &vector().cases[0];
    seed(&storage, "mismatched", case.legacy_rust.as_bytes());
    storage.row_store().update("kg_fact_canonical_values",
        BTreeMap::from([("normalized_value".to_string(), TypedValue::Text("something else".into()))]),
        &StoragePredicate::Eq(Column::new("kg_fact_canonical_values", "fact_id"), TypedValue::Text("mismatched".into()))).unwrap();
    let before = payloads(&storage);
    assert_eq!(converge_canonical_payloads(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap(),
        CanonicalPayloadConvergenceReport { examined: 1, rewritten: 0, current: 0, unreadable: 1 });
    assert_eq!(payloads(&storage), before);
    assert_eq!(FactCanonicalValueStore::values(storage.row_store().as_ref(), &["mismatched".into()]).unwrap().len(), 0);
}

/// The temporal precision column is an identity column too: `insert` writes
/// it, so a row whose column disagrees with its payload is left alone.
#[test]
fn a_row_whose_temporal_precision_disagrees_is_left_alone() {
    let db = TempDb::new();
    let storage = storage(&db);
    storage.open(&FactCanonicalValueStore::schema_declaration()).unwrap();
    seed(&storage, "dated", vector().cases[2].legacy_rust.as_bytes());
    storage.row_store().update("kg_fact_canonical_values",
        BTreeMap::from([("temporal_precision".to_string(), TypedValue::Text("year".into()))]),
        &StoragePredicate::Eq(Column::new("kg_fact_canonical_values", "fact_id"), TypedValue::Text("dated".into()))).unwrap();
    let before = payloads(&storage);
    assert_eq!(converge_canonical_payloads(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap(),
        CanonicalPayloadConvergenceReport { examined: 1, rewritten: 0, current: 0, unreadable: 1 });
    assert_eq!(payloads(&storage), before);
}

/// More rows than one page (256): every row is converted exactly once.
// slow: the 600-row shared canonical_payload_v1.json paging vector is kept
// byte-identical across ports and crosses the shipping 256-row page boundary.
#[test]
fn the_pass_pages_past_the_first_page() {
    let db = TempDb::new();
    let storage = storage(&db);
    storage.open(&FactCanonicalValueStore::schema_declaration()).unwrap();
    let case = &vector().cases[0];
    for index in 0..600 { seed(&storage, &format!("fact-{index:04}"), case.legacy_rust.as_bytes()); }
    assert_eq!(converge_canonical_payloads(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap(),
        CanonicalPayloadConvergenceReport { examined: 600, rewritten: 600, current: 0, unreadable: 0 });
    assert!(payloads(&storage).values().all(|payload| payload == &case.payload));
    assert_eq!(converge_canonical_payloads(storage, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap(),
        CanonicalPayloadConvergenceReport { examined: 600, rewritten: 0, current: 600, unreadable: 0 });
}

/// Rows whose fact id is not text (written outside the kit, e.g. a BLOB) fill
/// whole pages without stalling the pass; each is counted unreadable once.
#[test]
fn non_text_fact_ids_neither_stall_nor_vanish() {
    let db = TempDb::new();
    let storage = storage(&db);
    storage.open(&FactCanonicalValueStore::schema_declaration()).unwrap();
    let case = &vector().cases[0];
    seed(&storage, "text-id", case.legacy_rust.as_bytes());
    {
        let connection = persistence_kit::encryption::sqlite_open_v2(
            &db.0,
            rusqlite::OpenFlags::default(),
        )
        .expect("SQLite initialisation refused")
        .unwrap();
        for index in 0..300_u32 {
            connection.execute("insert into kg_fact_canonical_values(fact_id,catalog_id,shape_id,value_type,normalized_value,\
                temporal_precision,payload_version,canonical_payload) values(?1,'c','s','text','v',NULL,1,?2)",
                rusqlite::params![index.to_be_bytes().to_vec(), case.legacy_rust.as_bytes()]).unwrap();
        }
    }
    assert_eq!(converge_canonical_payloads(storage, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap(),
        CanonicalPayloadConvergenceReport { examined: 301, rewritten: 1, current: 0, unreadable: 300 });
}
