// codechi:test rit
//! The inbound sensitivity ceiling's shared case list (LOCUSKIT_SPEC
//! § FACT_SOURCE_REGRADE, Receiver, The ceiling, both ports),
//! `../Tests/Conformance/sensitivity_ceiling_v1.json`, run against
//! [`SensitivityFilteredStorage`] over SQLite on the six tables that carry
//! `adjectiveBitmap`. Every case goes through `insert_sync`, `upsert_sync` and
//! an `insert_sync` inside a transaction; the ceiling refuses in the vector's
//! order (letter case, type, above the ceiling, unfileable), and a refused row
//! writes nothing. The tombstone cases pin the `delete_sync` guard.
//! Swift twin: `SensitivityCeilingConformanceTests`, which reads the same file
//! and must refuse the same rows with the same kind of refusal.
//! Over 150 lines: one behaviour's tests (the inbound ceiling over the shared case list) and the probe they share, kept whole under 300.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use crate::scratch::ScratchDir;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::sensitivity_filtered_storage::SensitivityFilteredStorage;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::*;
use serde_json::Value;
use uuid::Uuid;

fn vector() -> Value {
    serde_json::from_str(include_str!("../../Tests/Conformance/sensitivity_ceiling_v1.json")).expect("shared ceiling vector")
}

/// A SQLite estate holding the six tables, shaped only as far as the ceiling
/// and the inbound seam read them: the seam reads a drawer's stored bits and a
/// fact's source. The estate lives in a scratch directory that drops with the
/// probe. `base` is declared before `_scratch`, and fields drop in declaration
/// order, so the store closes before the directory and its SQLite siblings go.
struct Probe { base: Arc<dyn Storage>, _scratch: ScratchDir }
fn probe(tables: &[String]) -> Probe {
    let scratch = ScratchDir::new("ceiling");
    let path = scratch.file("ceiling.sqlite");
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: 5.0 });
    let base: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("create"));
    let declarations = tables.iter().map(|name| {
        let mut columns = vec![ColumnDeclaration::text("id"), ColumnDeclaration::bitmap("adjectiveBitmap").nullable(),
                               ColumnDeclaration::bitmap("operationalBitmap").nullable()];
        if name == "kg_facts" { columns.push(ColumnDeclaration::text("sourceDrawerID").nullable()); }
        TableDeclaration::new(name, columns, vec!["id".to_string()])
    }).collect();
    base.open(&SchemaDeclaration::new("SensitivityCeilingProbe", 1, declarations)).expect("schema");
    Probe { base, _scratch: scratch }
}

fn tier(raw: &Value) -> AdjectiveSensitivity {
    let raw = raw.as_i64().expect("ceiling");
    assert!(matches!(raw, 0 | 16 | 32 | 48), "a ceiling is a tier");
    AdjectiveSensitivity::from_raw(raw)
}

/// The case's row: its id and, unless absent, its bitmap under the case's key
/// in the case's encoding.
fn row(case: &Value, id: &str) -> BTreeMap<String, TypedValue> {
    let mut values = BTreeMap::from([("id".to_string(), TypedValue::Text(id.into()))]);
    let key = case["key"].as_str().unwrap().to_string();
    let value = case["value"].as_i64().unwrap();
    match case["type"].as_str().unwrap() {
        "bitmap" => { values.insert(key, TypedValue::Bitmap(value)); }
        "int" => { values.insert(key, TypedValue::Int(value)); }
        "text" => { values.insert(key, TypedValue::Text(value.to_string())); }
        "real" => { values.insert(key, TypedValue::Float(value as f64)); }
        _ => {}
    }
    if let (Some(extra), Some(bits)) = (case["extraKey"].as_str(), case["extraValue"].as_i64()) {
        values.insert(extra.to_string(), TypedValue::Bitmap(bits));
    }
    values
}

/// The vector's name for a refusal, plus its detail when it has one. The
/// ceiling refusal names the field and the ceiling, never a value.
fn refusal(error: &StorageError) -> (String, String) {
    match error {
        StorageError::TypeMismatch { column, .. } if column == "adjectiveBitmap" => ("type".into(), String::new()),
        StorageError::ConstraintViolation { detail } if detail.contains("letter case") => ("letterCase".into(), detail.clone()),
        StorageError::ConstraintViolation { detail } if detail.contains("above the sync ceiling") => ("ceiling".into(), detail.clone()),
        StorageError::ConstraintViolation { detail } => ("unfileable".into(), detail.clone()),
        other => (format!("other: {other:?}"), String::new()),
    }
}

fn count(base: &Arc<dyn Storage>, table: &str) -> usize { base.row_store().count(table, None).unwrap() }

#[test]
fn every_case_is_admitted_or_refused_as_the_shared_list_says_on_all_six_tables_and_every_write_path() {
    let vector = vector();
    assert_eq!(vector["format"], "sensitivity-ceiling-v1");
    let tables: Vec<String> = vector["tables"].as_array().unwrap().iter().map(|t| t.as_str().unwrap().to_string()).collect();
    assert_eq!(tables.len(), 6);
    let cases = vector["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 27);
    let p = probe(&tables);
    for (index, case) in cases.iter().enumerate() {
        let name = case["name"].as_str().unwrap();
        let expect = case["expect"].as_str().unwrap();
        let ceiling = SensitivityFilteredStorage::new(p.base.clone(), tier(&case["ceiling"]), crate::support::fixed_clock::fixed_clock());
        for table in &tables {
            for path in ["insert_sync", "upsert_sync", "transaction"] {
                let label = format!("{name} / {table} / {path}");
                let values = row(case, &format!("c{index}-{path}"));
                let before = count(&p.base, table);
                let result = match path {
                    "insert_sync" => ceiling.row_store().insert_sync(table, values).map(|_| ()),
                    "upsert_sync" => ceiling.row_store().upsert_sync(table, values, &["id".to_string()]).map(|_| ()),
                    _ => ceiling.transaction(IsolationLevel::Serializable, &mut |txn| {
                        txn.row_store().insert_sync(table, values.clone()).map(|_| ())
                    }),
                };
                match result {
                    Ok(()) => {
                        assert_eq!(expect, "admit", "{label}: admitted");
                        assert_eq!(count(&p.base, table), before + 1, "{label}: written");
                    }
                    Err(error) => {
                        let (kind, detail) = refusal(&error);
                        assert_eq!(kind, expect, "{label}: refused as {kind}");
                        let value = case["value"].as_i64().unwrap().to_string();
                        if let Some(field) = case["field"].as_str() {
                            assert!(detail.contains("adjectiveBitmap") && detail.contains(field), "{label}: names the field");
                        }
                        if kind == "ceiling" || kind == "unfileable" {
                            // A whole number in the text, so "bits 6-11" is not read as -1.
                            let named = detail.split(|c: char| !(c.is_ascii_digit() || c == '-')).any(|token| token == value);
                            assert!(!named, "{label}: names no value");
                        }
                        if kind == "letterCase" {
                            // The variant key sent: the extra key when the case has one.
                            let variant = case["extraKey"].as_str().or(case["key"].as_str()).unwrap();
                            assert!(!detail.contains(variant), "{label}: names no key");
                        }
                        assert_eq!(count(&p.base, table), before, "{label}: nothing written");
                    }
                }
            }
        }
    }
}

#[test]
fn an_inbound_tombstone_is_blocked_when_any_row_it_matches_is_above_the_ceiling_here_case_twins_included_and_forwarded_otherwise_on_all_six_tables() {
    let vector = vector();
    let tables: Vec<String> = vector["tables"].as_array().unwrap().iter().map(|t| t.as_str().unwrap().to_string()).collect();
    let tombstones = vector["tombstones"].as_array().unwrap();
    assert_eq!(tombstones.len(), 10);
    let p = probe(&tables);
    for (index, item) in tombstones.iter().enumerate() {
        let name = item["name"].as_str().unwrap();
        let expect = item["expect"].as_str().unwrap();
        let ceiling = SensitivityFilteredStorage::new(p.base.clone(), tier(&item["ceiling"]), crate::support::fixed_clock::fixed_clock());
        let stored = item["stored"].as_i64().unwrap();
        for table in &tables {
            let insert = |id: String, bits: i64| p.base.row_store().insert(table, BTreeMap::from([
                ("id".to_string(), TypedValue::Text(id)),
                ("adjectiveBitmap".to_string(), TypedValue::Bitmap(bits)),
            ])).unwrap();
            let (predicate, held) = match item["twin"].as_i64() {
                // One UUID held as two rows, lower-case text with `stored` and upper-case
                // text with `twin`, both matched by the engine's tombstone predicate (`federation.rs` `apply_record`).
                Some(twin) => {
                    let key = Uuid::new_v4();
                    insert(key.to_string(), stored);
                    insert(key.to_string().to_uppercase(), twin);
                    (StoragePredicate::In(Column::new(table, "id"), vec![TypedValue::Uuid(key),
                        TypedValue::Text(key.to_string()), TypedValue::Text(key.to_string().to_uppercase())]), 2)
                }
                None => {
                    let id = format!("t{index}");
                    insert(id.clone(), stored);
                    (StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Text(id)), 1)
                }
            };
            let deleted = ceiling.row_store().delete_sync(table, &predicate).unwrap();
            let left = p.base.row_store().count(table, Some(&predicate)).unwrap();
            assert_eq!(deleted, if expect == "deleted" { held } else { 0 }, "{name} / {table}");
            assert_eq!(left, if expect == "kept" { held } else { 0 }, "{name} / {table}");
        }
    }
}

/// The ceiling's tombstone pre-read propagates its error: a peer's `delete_sync`
/// on a table whose read fails with a typed refusal (the shape an undeclared
/// table takes) is refused with that error before the delete reaches the base,
/// directly and inside a caller's block, so the matched row stays. The ceiling
/// is built over the inbound seam over the faulting store.
#[test]
fn a_tombstone_whose_ceiling_pre_read_fails_is_refused_with_that_error_and_deletes_nothing() {
    use persistence_kit::test_support::{FaultCell, FaultingStorage};
    let refusal = StorageError::InvalidQuery { detail: "undeclared table: notes".into() };
    for in_transaction in [false, true] {
        let inner: Arc<dyn Storage> = Arc::new(persistence_kit::inmemory::InMemoryStorage::with_estate(Uuid::new_v4()));
        inner.open(&SchemaDeclaration::new("ceiling-pre-read", 1, vec![TableDeclaration::new(
            "notes", vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("body")], vec!["id".to_string()])])).unwrap();
        inner.row_store().insert("notes", BTreeMap::from([
            ("id".to_string(), TypedValue::Text("n".into())), ("body".to_string(), TypedValue::Text("a note".into())),
        ])).unwrap();
        let cell = FaultCell::for_table("notes");
        cell.arm(refusal.clone());
        let ceiling = SensitivityFilteredStorage::new(Arc::new(FaultingStorage::new(inner.clone(), cell.clone())),
            AdjectiveSensitivity::Elevated, crate::support::fixed_clock::fixed_clock());
        let predicate = StoragePredicate::Eq(Column::new("notes", "id"), TypedValue::Text("n".into()));
        let outcome = if in_transaction {
            let mut deleted = Ok(0);
            let outer = ceiling.transaction(IsolationLevel::Serializable, &mut |txn| {
                deleted = txn.row_store().delete_sync("notes", &predicate);
                deleted.clone().map(|_| ())
            });
            outer.and(deleted)
        } else {
            ceiling.row_store().delete_sync("notes", &predicate)
        };
        assert_eq!(outcome, Err(refusal.clone()), "in transaction {in_transaction}: the pre-read error is the refusal");
        assert_eq!(inner.row_store().count("notes", None).unwrap(), 1, "in transaction {in_transaction}: nothing deleted");
    }
}

#[test]
fn the_ceiling_over_a_held_seam_behaves_as_one_built_with_new() {
    let tables = vec!["drawers".to_string(), "kg_facts".to_string(), "proposals".to_string()];
    let span_indexed = locus_kit::drawer_operational::DrawerFeatureFlags::SPAN_INDEXED;
    for sensitivity in [AdjectiveSensitivity::Elevated, AdjectiveSensitivity::Restricted] {
        let a = probe(&tables);
        let b = probe(&tables);
        let built = SensitivityFilteredStorage::new(a.base.clone(), sensitivity, crate::support::fixed_clock::fixed_clock());
        let reads = Arc::new(AtomicUsize::new(0));
        let fixed = crate::support::fixed_clock::fixed_clock();
        let counted = reads.clone();
        let counting_clock: Arc<dyn Fn() -> i64 + Send + Sync> = Arc::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
            fixed()
        });
        let over = SensitivityFilteredStorage::over(
            Arc::new(locus_kit::inbound_sync::InboundSyncStorage::new(b.base.clone(), counting_clock)), sensitivity);
        assert_eq!(reads.load(Ordering::SeqCst), 0, "{sensitivity:?}: over reads no clock");
        assert_eq!(built.sync_ceiling(), sensitivity);
        assert_eq!(over.sync_ceiling(), sensitivity);
        for (ceiling, probe) in [(&built, &a), (&over, &b)] {
            ceiling.row_store().insert_sync("drawers", BTreeMap::from([
                ("id".to_string(), TypedValue::Text("d1".into())),
                ("adjectiveBitmap".to_string(), TypedValue::Bitmap(16 << 6)),
                ("operationalBitmap".to_string(), TypedValue::Bitmap(span_indexed)),
            ])).unwrap();
            let stored = probe.base.row_store().query("drawers", None, &[], None, None).unwrap();
            assert_eq!(stored.len(), 1, "{sensitivity:?}");
            assert_eq!(stored[0].get("operationalBitmap"), Some(&TypedValue::Bitmap(0)), "{sensitivity:?}: the seam cleared bit 27");
            let refused = ceiling.row_store().insert_sync("proposals", BTreeMap::from([
                ("id".to_string(), TypedValue::Text("p1".into())),
                ("adjectiveBitmap".to_string(), TypedValue::Bitmap(7 << 18)),
            ]));
            assert!(matches!(refused, Err(StorageError::ConstraintViolation { .. })), "{sensitivity:?}: {refused:?}");
            assert_eq!(count(&probe.base, "proposals"), 0, "{sensitivity:?}");
        }
    }
}
