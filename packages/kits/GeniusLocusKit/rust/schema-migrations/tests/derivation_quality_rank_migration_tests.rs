#![cfg(feature = "migration-v1-15-to-v1-16")]
// codechi:test rit
//! The 1.15 → 1.16 derivation quality rank capsule and the rank backfill
//! upgrade step. Twin of Swift `DerivationQualityRankMigrationTests`.
#[path = "open_historical_layout.rs"]
mod fixture;

use std::{collections::BTreeMap, sync::Arc};
use genius_locus_kit::{derivations::DerivationStore, estate_format::{EstateFormatStore, EstateFormatVersion}, hydration::*};
use genius_locus_kit_migrations::{backfill_derivation_quality_ranks, migrate_derivation_quality_rank,
    DerivationQualityRankBackfillReport, DerivationQualityRankMigrationError};
use persistence_kit::{inmemory::InMemoryStorage, BackendConfiguration, Column, EstateConfiguration, SqliteStorage, Storage,
    StoragePredicate, TypedValue};

const NOW: i64 = 1_790_300_000_000;

// Per-test scratch directories removed on drop, pass or panic.
use crate::scratch;

/// A SQLite path in its own scratch directory; the directory, with the file's
/// `-wal` / `-shm` and every sibling the estate writes beside it, goes when
/// the value drops.
/// The last field is the guard: held for its drop, never read.
struct TempDb(std::path::PathBuf, #[allow(dead_code)] scratch::ScratchDir);
impl TempDb {
    fn new() -> Self { let dir = scratch::ScratchDir::new("quality-rank-migration"); Self(dir.join("estate.sqlite"), dir) }
}

fn result_row(id: &str, rank: TypedValue) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([("id".to_string(), TypedValue::Text(id.into())), ("result_digest".to_string(), TypedValue::Text(format!("d-{id}"))),
        ("work_key_digest".to_string(), TypedValue::Text(format!("w-{id}"))), ("source_id".to_string(), TypedValue::Text("s".into())),
        ("task_id".to_string(), TypedValue::Text("fact-extraction".into())), ("quality_profile_id".to_string(), TypedValue::Text("p".into())),
        ("outcome".to_string(), TypedValue::Text("completeEmpty".into())), ("created_at".to_string(), TypedValue::Int(1)),
        ("envelope".to_string(), TypedValue::Blob(b"{}".to_vec())), ("quality_rank".to_string(), rank)])
}

/// A format-`stamp` estate: GeniusLocusKitDerivations ledger at 1 and the
/// frozen 1.15 composite, with one result staged before the rank existed.
fn historical(stamp: EstateFormatVersion) -> (TempDb, Arc<dyn Storage>) {
    let db = TempDb::new();
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: db.0.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 })).unwrap());
    let frozen = pre_quality_rank_composite_schema();
    let mut derivations = DerivationStore::schema_declaration();
    derivations.version = 1;
    derivations.migrations.clear();
    derivations.tables = frozen.tables.iter().filter(|table| derivations.tables.iter().any(|owned| owned.name == table.name)).cloned().collect();
    storage.open(&locus_kit::schema::schema()).unwrap();
    storage.open(&derivations).unwrap();
    fixture::open_historical_layout(storage.as_ref(), &frozen);
    EstateFormatStore::new(Arc::clone(&storage)).stamp(stamp, NOW).unwrap();
    let mut row = result_row("legacy", TypedValue::Null);
    row.remove("quality_rank");
    storage.row_store().insert("derivation_results", row).unwrap();
    (db, storage)
}

fn legacy_row(storage: &dyn Storage) -> BTreeMap<String, TypedValue> {
    storage.row_store().query("derivation_results", Some(&StoragePredicate::Eq(Column::new("derivation_results", "id"),
        TypedValue::Text("legacy".into()))), &[], Some(1), None).unwrap().remove(0).values
}

#[test]
fn the_frozen_1_15_composite_is_the_current_one_without_the_rank() {
    let current = replication_schema();
    let frozen = pre_quality_rank_composite_schema();
    assert_eq!(frozen.version, 54);
    let rank = |schema: &persistence_kit::SchemaDeclaration| schema.tables.iter().find(|t| t.name == "derivation_results")
        .map(|t| t.columns.iter().any(|c| c.name == "quality_rank"));
    assert_eq!(rank(&current), Some(true));
    for schema in [frozen, pre_template_mask_composite_schema(), pre_p14_composite_schema(), pre_p11_composite_schema(), pre_p06_composite_schema()] {
        assert_eq!(rank(&schema), Some(false), "{}", schema.version);
    }
    assert_eq!(EstateFormatVersion::CURRENT, EstateFormatVersion::V1_19);
}

#[test]
fn a_format_1_15_estate_gains_the_rank_column_and_stamps_1_16_once() {
    let (db, storage) = historical(EstateFormatVersion::V1_15);
    let before = legacy_row(storage.as_ref());
    assert!(!before.contains_key("quality_rank"));
    migrate_derivation_quality_rank(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).unwrap();
    let reopened: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: db.0.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 })).unwrap());
    reopened.open_existing(&DerivationStore::schema_declaration()).unwrap();
    let after = legacy_row(reopened.as_ref());
    assert!(matches!(after.get("quality_rank"), None | Some(TypedValue::Null)), "{:?}", after.get("quality_rank"));
    for (key, value) in before { assert_eq!(after.get(&key), Some(&value), "{key}"); }
    assert_eq!(storage.current_schema_version_for("GeniusLocusKitDerivations").unwrap(), 2);
    assert_eq!(storage.current_schema_version_for("GeniusLocusKit").unwrap(), composite_schema().version);
    assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_16));
    migrate_derivation_quality_rank(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW + 1).unwrap();
    assert_eq!(storage.row_store().count("derivation_results", None).unwrap(), 1);
    assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_16));
}

#[test]
fn any_other_stamp_is_refused_without_change() {
    let (_db, storage) = historical(EstateFormatVersion::V1_14);
    assert_eq!(migrate_derivation_quality_rank(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW),
        Err(DerivationQualityRankMigrationError::UnsupportedFormat(Some(EstateFormatVersion::V1_14))));
    assert!(!legacy_row(storage.as_ref()).contains_key("quality_rank"));
    assert_eq!(storage.current_schema_version_for("GeniusLocusKitDerivations").unwrap(), 1);
    assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_14));
}

#[test]
fn the_backfill_copies_each_pointers_rank_onto_its_result_once() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    storage.open(&DerivationStore::schema_declaration()).unwrap();
    // Accepted before 1.16 (no rank), already ranked, retained (no pointer),
    // and a pointer whose result is gone.
    for row in [result_row("accepted", TypedValue::Null), result_row("ranked", TypedValue::Int(4)), result_row("retained", TypedValue::Null)] {
        storage.row_store().insert("derivation_results", row).unwrap();
    }
    for (id, result, rank) in [("p1", "accepted", 7), ("p2", "ranked", 4), ("p3", "gone", 2)] {
        storage.row_store().insert("derivation_acceptance", BTreeMap::from([("id".to_string(), TypedValue::Text(id.into())),
            ("work_key_digest".to_string(), TypedValue::Text(format!("w-{result}"))), ("result_id".to_string(), TypedValue::Text(result.into())),
            ("result_digest".to_string(), TypedValue::Text(format!("d-{result}"))), ("source_revision_digest".to_string(), TypedValue::Text("r".into())),
            ("quality_rank".to_string(), TypedValue::Int(rank)), ("outcome".to_string(), TypedValue::Text("completeEmpty".into()))])).unwrap();
    }
    let first = backfill_derivation_quality_ranks(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap();
    assert_eq!(first, DerivationQualityRankBackfillReport { examined: 3, backfilled: 1, current: 1, missing: 1 });
    let rank = |id: &str| storage.row_store().query("derivation_results", Some(&StoragePredicate::Eq(Column::new("derivation_results", "id"),
        TypedValue::Text(id.into()))), &[], Some(1), None).unwrap().remove(0).values.get("quality_rank").cloned();
    assert_eq!(rank("accepted"), Some(TypedValue::Int(7)));
    assert_eq!(rank("ranked"), Some(TypedValue::Int(4)));
    assert!(matches!(rank("retained"), None | Some(TypedValue::Null)), "an unranked retained result stays unranked");
    let second = backfill_derivation_quality_ranks(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap();
    assert_eq!(second, DerivationQualityRankBackfillReport { examined: 3, backfilled: 0, current: 2, missing: 1 });
}

#[test]
fn an_estate_before_derivations_v2_has_nothing_to_backfill() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    assert_eq!(backfill_derivation_quality_ranks(storage, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap(), DerivationQualityRankBackfillReport::default());
}

/// The camelCase outcome spelling is rewritten to the stored one in both
/// derivation tables, once; the single-word outcomes are left alone. Twin of
/// Swift "camelCase derivation outcomes are rewritten to the stored spelling, once".
#[test]
fn camel_case_derivation_outcomes_are_rewritten_to_the_stored_spelling_once() {
    use genius_locus_kit::derivations::DerivationOutcome;
    use genius_locus_kit_migrations::{normalize_derivation_outcome_spellings, stored_outcome_spelling, DerivationOutcomeSpellingReport};
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    storage.open(&DerivationStore::schema_declaration()).unwrap();
    for (id, outcome) in [("a", "completeEmpty"), ("b", "complete_empty"), ("c", "completeWithResults"), ("d", "partial")] {
        let mut row = result_row(id, TypedValue::Null);
        row.insert("outcome".into(), TypedValue::Text(outcome.into()));
        storage.row_store().insert("derivation_results", row).unwrap();
    }
    storage.row_store().insert("derivation_acceptance", BTreeMap::from([("id".to_string(), TypedValue::Text("p".into())),
        ("work_key_digest".to_string(), TypedValue::Text("w-a".into())), ("result_id".to_string(), TypedValue::Text("a".into())),
        ("result_digest".to_string(), TypedValue::Text("d-a".into())), ("source_revision_digest".to_string(), TypedValue::Text("r".into())),
        ("quality_rank".to_string(), TypedValue::Int(1)), ("outcome".to_string(), TypedValue::Text("filteredNegative".into()))])).unwrap();
    assert_eq!(normalize_derivation_outcome_spellings(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap(),
        DerivationOutcomeSpellingReport { results: 2, acceptances: 1 });
    let outcome = |table: &str, id: &str| storage.row_store().query(table, Some(&StoragePredicate::Eq(Column::new(table, "id"),
        TypedValue::Text(id.into()))), &[], Some(1), None).unwrap().remove(0).values.get("outcome").cloned();
    for (id, want) in [("a", "complete_empty"), ("b", "complete_empty"), ("c", "complete_with_results"), ("d", "partial")] {
        assert_eq!(outcome("derivation_results", id), Some(TypedValue::Text(want.into())));
    }
    assert_eq!(outcome("derivation_acceptance", "p"), Some(TypedValue::Text("filtered_negative".into())));
    assert_eq!(stored_outcome_spelling(DerivationOutcome::CompleteEmpty), "complete_empty");
    assert_eq!(normalize_derivation_outcome_spellings(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap(), DerivationOutcomeSpellingReport::default());
    let unopened: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    assert_eq!(normalize_derivation_outcome_spellings(unopened, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap(), DerivationOutcomeSpellingReport::default());
}
