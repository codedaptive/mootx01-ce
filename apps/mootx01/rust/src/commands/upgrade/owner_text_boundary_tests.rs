// codechi:test rit
//! Every owner API the steps call that returns an opaque `String` reaches the
//! step's failure as owner text labelled with the crate and function that
//! returned it, never as a typed owner value (S-134).

use super::*;
use genius_locus_kit::EstateRecord;
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;

mod support;
use support::*;

#[test]
fn a_registry_open_failure_is_owner_text_labelled_with_the_registry_function() {
    const OWNER: &str = "AriaMcpKit estate_registry::EstateRegistry::new_sqlite_for_maintenance_with_report_at";
    let root = tempfile::tempdir().unwrap();
    let record = unreadable_estate(root.path());
    let failure = maintenance_registry(&record.database_path().display().to_string(), 1_700_000_000_123).err()
        .expect("an estate whose key cannot be loaded does not open");
    let StepCause::OwnerText { owner, text } = &failure else { panic!("the registry's String is labelled owner text: {failure:?}") };
    assert_eq!(*owner, OWNER);
    assert!(text.starts_with("aria-mcp: cannot open SQLite estate at "), "the registry's own text: {text}");
    let steps: [(&str, fn(&EstateRecord, i64) -> StepResult, &str); 6] = [
        ("span encode", run_span_encode_backfill, OWNER),
        ("vector reclaim", run_vector_reclaim, OWNER),
        ("derivation rank", |record, now_ms| run_derivation_quality_rank_backfill(record, &mint_schema_upgrade_admission(), now_ms), OWNER),
        ("canonical payload", |record, now_ms| run_canonical_payload_convergence(record, &mint_schema_upgrade_admission(), now_ms), OWNER),
        ("recall time", |record, now_ms| run_recall_time_convergence(record, &mint_schema_upgrade_admission(), now_ms), OWNER),
        ("ssc facts", run_ssc_facts_backfill, OWNER),
    ];
    let mut wrong = Vec::new();
    for (name, step, expected) in steps {
        let root = tempfile::tempdir().unwrap();
        let record = unreadable_estate(root.path());
        match step(&record, 1_700_000_000_123) {
            Err(cause) if owner_of(&cause) == Some(expected) => {}
            other => wrong.push(format!("{name}: expected owner text from {expected}, got {other:?}")),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_matrix_storage_open_failure_keeps_the_owner_value_and_names_the_storage_function() {
    let root = tempfile::tempdir().unwrap();
    let record = unreadable_estate(root.path());
    let failure = run_matrix_records_upgrade(&record, &mint_schema_upgrade_admission(), 1_700_000_000_123).unwrap_err();
    let StepCause::Owner { cause, rendered } = &failure else { panic!("the storage error stays typed: {failure:?}") };
    assert!(cause.as_ref().as_any().is::<persistence_kit::StorageError>(), "{cause:?}");
    assert!(rendered.starts_with("PersistenceKit SqliteStorage::new: estate storage open: "), "{rendered}");
}

/// The coordinator's cursor rewind refuses a handle it did not open; the
/// step's mapping labels that text with the function that returned it.
#[test]
fn a_rewind_failure_is_owner_text_labelled_with_the_coordinator_function() {
    use locus_kit::drawer_store::DrawerStore;
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("estate.db");
    let store: std::sync::Arc<dyn DrawerStore> = std::sync::Arc::new(
        locus_kit::drawer_store_sqlite::SqliteDrawerStore::from_path(path.to_str().unwrap(), 0, None, 5.0).unwrap());
    let mut holder = genius_locus_kit::EstateCoordinator::new();
    let handle = holder.open(store, locus_kit::estate_types::OwnerCredentials::new("fixture"), 0, 100).unwrap();
    let other = genius_locus_kit::EstateCoordinator::new();
    let failure = rewind_derivation_acceptance(&other, &handle).unwrap_err();
    let StepCause::OwnerText { owner, text } = &failure else { panic!("the rewind's String is labelled owner text: {failure:?}") };
    assert_eq!(*owner, "GeniusLocusKit EstateCoordinator::rewind_derivation_acceptance");
    assert_eq!(text, "estate not open");
}
