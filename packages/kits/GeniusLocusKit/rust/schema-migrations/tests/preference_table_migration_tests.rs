// codechi:test rit
//! The `mootx01 upgrade` preference table step (`preference_table_migration.rs`)
//! on fixture settings directories, never a live one:
//!
//! - move: every moved value is copied exactly, the moved keys leave
//!   config.json after the copy and every other key stays; a second run is a
//!   no-op that leaves the file byte-for-byte.
//! - shared: while another estate still reads the file the keys stay, and a
//!   rerun copies nothing more.
//! - kept: a row the table already holds is never overwritten.
//! - refusals: a file the readers refuse refuses the step with both ports'
//!   text and changes nothing.
//!
//! Swift twin: PreferenceTableMigrationTests.swift.

use std::collections::BTreeMap;
use std::sync::Arc;

use genius_locus_kit::estate_preference_table::{EstatePreferenceRow as Row, EstatePreferenceTable};
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit_migrations::preference_table_migration::{self as migration, PreferenceTableMigrationError as E,
    PreferenceTableMigrationReport as Report};
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};

const NOW: i64 = 1_790_000_000_000;
const FULL: &str = r#"{"daemon":{"stats_store":"/kept"},"encoder":{"compute_unit":"gpu"},"fact_extraction":{"judge":"on","judge_package":"/pkg/judge","selector_package":"/pkg/sel","threshold_mode":"curves"},"recall":{"candidate_pick":"legacy","effort":"high"}}"#;

/// A settings directory holding `config.json`; it goes when the returned guard
/// drops, pass or panic.
fn fixture(text: &str) -> crate::scratch::ScratchDir {
    let dir = crate::scratch::ScratchDir::new("pref-migration");
    std::fs::write(dir.join("config.json"), text).unwrap();
    dir
}

fn table() -> EstatePreferenceTable {
    let storage: Arc<dyn Storage> =
        Arc::new(InMemoryStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory)));
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::CURRENT, NOW).unwrap();
    EstatePreferenceTable::new(storage)
}

fn config(dir: &std::path::Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(dir.join("config.json")).unwrap()).unwrap()
}

const ALL: [Row; 4] = [Row::RecallEffort, Row::RecallCandidatePick, Row::FactJudge, Row::FactThresholdMode];

#[test]
fn every_moved_value_is_copied_exactly_then_the_keys_leave_config_json_and_a_rerun_is_a_no_op() {
    let dir = fixture(FULL);
    let table = table();
    let report = migration::run(&dir, &table, Some(&mint_schema_upgrade_admission()), NOW, &mut || true).unwrap();
    assert_eq!(report, Report { found: ALL.to_vec(), copied: ALL.to_vec(), removed_from_settings: true });
    assert_eq!(table.values().unwrap(), BTreeMap::from([
        (Row::RecallEffort, "high".to_string()), (Row::RecallCandidatePick, "legacy".to_string()),
        (Row::FactJudge, "on".to_string()), (Row::FactThresholdMode, "curves".to_string()),
    ]));
    let left = config(&dir);
    assert!(left.get("recall").is_none(), "an emptied section is removed");
    assert_eq!(left["fact_extraction"], serde_json::json!({"judge_package": "/pkg/judge", "selector_package": "/pkg/sel"}));
    assert_eq!(left["daemon"], serde_json::json!({"stats_store": "/kept"}));
    assert_eq!(left["encoder"], serde_json::json!({"compute_unit": "gpu"}));

    let before = std::fs::read(dir.join("config.json")).unwrap();
    let again = migration::run(&dir, &table, Some(&mint_schema_upgrade_admission()), NOW, &mut || panic!("nothing to remove")).unwrap();
    assert_eq!(again, Report::default());
    assert_eq!(std::fs::read(dir.join("config.json")).unwrap(), before);
    assert_eq!(table.values().unwrap().len(), 4);
}

#[test]
fn while_another_estate_still_reads_the_file_the_keys_stay_and_a_rerun_copies_nothing_more() {
    let dir = fixture(FULL);
    let table = table();
    let first = migration::run(&dir, &table, Some(&mint_schema_upgrade_admission()), NOW, &mut || false).unwrap();
    assert_eq!(first.copied.len(), 4);
    assert!(!first.removed_from_settings);
    assert_eq!(std::fs::read(dir.join("config.json")).unwrap(), FULL.as_bytes());
    let second = migration::run(&dir, &table, Some(&mint_schema_upgrade_admission()), NOW, &mut || false).unwrap();
    assert_eq!((second.found.len(), second.copied.len(), second.removed_from_settings), (4, 0, false));
}

#[test]
fn a_row_the_table_already_holds_is_kept_never_overwritten() {
    let dir = fixture(r#"{"recall":{"effort":"high","candidate_pick":"legacy"}}"#);
    let table = table();
    table.set(Row::RecallEffort, "ultra", NOW).unwrap();
    let report = migration::run(&dir, &table, Some(&mint_schema_upgrade_admission()), NOW, &mut || true).unwrap();
    assert_eq!(report.copied, vec![Row::RecallCandidatePick]);
    assert_eq!(table.value(Row::RecallEffort).unwrap().as_deref(), Some("ultra"));
    assert_eq!(table.value(Row::RecallCandidatePick).unwrap().as_deref(), Some("legacy"));
}

#[test]
fn a_file_the_readers_refuse_refuses_the_step_and_changes_nothing() {
    for (text, error) in [
        (r#"{"recall":{"effort":"low","effort":"high"}}"#, E::RepeatsAKey),
        ("[]", E::NotAnObject),
        (r#"{"recall":{"effort":"low"},}"#, E::NotAnObject),
        (r#"{"recall":"high"}"#, E::SectionNotAnObject("recall".into())),
        (r#"{"fact_extraction":{"judge":true}}"#, E::NotAString("fact_extraction.judge".into())),
    ] {
        let dir = fixture(text);
        let table = table();
        assert_eq!(migration::run(&dir, &table, Some(&mint_schema_upgrade_admission()), NOW, &mut || true), Err(error), "{text}");
        assert!(!table.exists().unwrap(), "{text}");
        assert_eq!(std::fs::read(dir.join("config.json")).unwrap(), text.as_bytes(), "{text}");
    }
    assert_eq!(E::RepeatsAKey.to_string(), "config.json repeats a key");
    assert_eq!(E::NotAString("recall.effort".into()).to_string(), "config.json recall.effort is not a string");
}

#[test]
fn no_file_or_a_file_with_none_of_the_moved_keys_moves_nothing() {
    let empty = std::env::temp_dir().join(format!("pref-migration-none-{}", uuid::Uuid::new_v4()));
    let table = table();
    assert_eq!(migration::run(&empty, &table, Some(&mint_schema_upgrade_admission()), NOW, &mut || true).unwrap(), Report::default());
    let dir = fixture(r#"{"daemon":{"stats_store":"/kept"}}"#);
    assert!(migration::run(&dir, &table, Some(&mint_schema_upgrade_admission()), NOW, &mut || true).unwrap().found.is_empty());
    assert!(table.exists().unwrap(), "the step creates the table even with nothing to move");
}

/// The import runs once per estate: a row cleared after it stays
/// cleared while the shared file still holds the key, and an estate marked at
/// birth takes nothing. Swift twin: `PreferenceTableMigrationTests.importsOnce`.
#[test]
fn the_import_runs_once_so_a_cleared_row_stays_cleared_and_a_marked_estate_takes_nothing() {
    let dir = fixture(FULL);
    let table = table();
    assert!(!table.settings_imported().unwrap());
    migration::run(&dir, &table, Some(&mint_schema_upgrade_admission()), NOW, &mut || false).unwrap();
    assert!(table.settings_imported().unwrap());
    table.remove(Row::FactJudge).unwrap();
    let again = migration::run(&dir, &table, Some(&mint_schema_upgrade_admission()), NOW, &mut || false).unwrap();
    assert!(again.copied.is_empty());
    assert_eq!(table.value(Row::FactJudge).unwrap(), None);
    // The marker names no preference: no reader sees it.
    assert!(!table.values().unwrap().keys().any(|row| row.as_str().starts_with("preferences.")));
    let born = self::table();
    born.mark_settings_imported(NOW).unwrap();
    assert!(migration::run(&dir, &born, Some(&mint_schema_upgrade_admission()), NOW, &mut || false).unwrap().copied.is_empty());
    assert!(born.values().unwrap().is_empty());
}
