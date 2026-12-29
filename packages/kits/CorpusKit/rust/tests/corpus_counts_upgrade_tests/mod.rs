// Retired-counts upgrade tests, one subject per child module (declared at the end of this file).
// Past 150 lines: the header and the setup corpus_counts_upgrade_tests's child test modules share; one file keeps the helpers they share.
//! corpus_counts_upgrade_tests — the retired-counts upgrade owner entries.
//!
//! Subject: `CorpusProviderCountsStore::inspect_retired_legacy_counts` (read-only
//! classification of every counts row) and `delete_retired_legacy_counts` (the one
//! destructive owner entry). The delete rereads and reclassifies each candidate
//! inside a Serializable transaction, counts every exact-generation reference row
//! raw, and deletes only the exact two-key counts row when nothing references it.
//!
//! Every test drives the real store over an on-disk SQLite estate. Failure cases
//! wrap the estate's storage in `ProbeStorage`, which logs every row-store call and
//! injects one fault at a time. A rollback test lets the real DELETE execute before
//! the fault fires, so the rollback is proven against the database.
//!
//! Shared fixture: `Tests/SharedVectors/retired_counts_upgrade_vectors.json`, written
//! by the Swift test writer from the historical source. This module reads it and does
//! not regenerate it. Expected shape: a root object with an optional `provenance` and
//! a `vectors` array of `{ name, model_id, model_version, counts_hex, classification,
//! reason }`, where lower-camel labels map explicitly to public enum variants.
//! A null reason leaves that vector's reason unpinned.
//!
//! Tests:
//!   every_shared_vector_classifies_as_declared
//!   fixture_covers_every_class_the_upgrade_must_tell_apart
//!   inspect_lists_every_row_once_in_key_order
//!   inspect_writes_nothing
//!   short_counts_report_partial_magic_and_no_format_byte
//!   stock_retired_generations_without_references_are_would_delete
//!   delete_removes_only_the_exact_unreferenced_counts_row
//!   retried_delete_of_an_absent_generation_is_a_no_op
//!   delete_keeps_a_referenced_generation_and_its_references
//!   undecodable_reference_fields_still_count_toward_the_gate
//!   undecodable_timestamp_gates_the_delete_and_the_runner_fails_explicitly
//!   a_valid_referenced_retired_generation_is_integrity_clean
//!   only_the_exact_retired_key_is_considered
//!   a_reference_added_after_inspect_keeps_the_row_at_delete
//!   a_row_replaced_after_inspect_is_reclassified_inside_the_transaction
//!   delete_removes_only_the_owned_rows_and_keeps_every_other_fixture_row
//!   a_read_fault_inside_the_delete_transaction_is_typed_fatal
//!   a_delete_fault_is_typed_fatal_and_changes_nothing
//!   an_affected_count_that_is_not_one_rolls_back_the_real_delete
//!   a_read_failure_while_verifying_the_delete_rolls_back_the_real_delete
//!   a_late_body_failure_rolls_back_the_real_delete
//!   a_missing_basis_table_is_typed_fatal_for_inspect_and_delete

use crate::common::counts_integrity::{assert_integrity, verify_integrity};
use crate::scratch::ScratchDir;
use corpus_kit::basis_store::BasisStore;
use corpus_kit::corpus_provider_counts_store::{
    CorpusProviderCountsStore, PersistedCounts, PersistedCountsReference,
};
use corpus_kit::{
    CorpusCountsUpgradeAction, CorpusCountsUpgradeObservation, CorpusCountsUpgradeReport,
    CorpusKitError,
};
use persistence_kit::{
    BackendConfiguration, Column, EstateConfiguration, IsolationLevel, OrderClause, RowHandle,
    RowStore, SchemaDeclaration, SchemaKitRenameOutcome, SqliteStorage, Storage, StorageError,
    StorageObserver, StoragePredicate, StorageResult, StorageRow, StorageTransaction, TypedValue,
};
use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

// ─── Constants ───────────────────────────────────────────────────────────────

/// Epoch milliseconds stamped on every counts, reference and basis row. Never `now()`.
const NOW_MILLIS: i64 = 1_755_500_000_000;

const RI_ID: &str = "random-indexing-v1";
const LSA_ID: &str = "lsa-v1";
/// The retired generation: the only version the upgrade may delete.
const RETIRED_VERSION: &str = "1.0.0";
/// The current generation of both providers: never deleted by the upgrade.
const CURRENT_VERSION: &str = "1.1.0";
/// A model no provider owns.
const FOREIGN_ID: &str = "foreign-model-v1";

const COUNTS: &str = "corpus_provider_counts";
const REFERENCES: &str = "corpus_provider_count_references";
const BASIS: &str = "corpus_provider_basis";
const VOCAB: &str = "corpus_provider_vocab";
const TERM_DICTIONARY: &str = "corpus_provider_term_dictionary";
const TERM_PAYLOAD: &str = "corpus_provider_term_payload";
const ALL_TABLES: [&str; 6] = [
    COUNTS,
    REFERENCES,
    BASIS,
    VOCAB,
    TERM_DICTIONARY,
    TERM_PAYLOAD,
];

/// The counts blob the owner reads back for a key, or `None` when no row exists.
fn stored_counts(est: &Estate, model_id: &str, model_version: &str) -> Option<Vec<u8>> {
    est.store
        .load(model_id, model_version)
        .expect("load through the owner")
        .map(|row| row.counts)
}

fn seed_vocab_row(est: &Estate, model_id: &str, model_version: &str, term: &str) {
    upsert_row(
        est,
        VOCAB,
        vec![
            ("model_id", text(model_id)),
            ("model_version", text(model_version)),
            ("term", text(term)),
            ("vector", TypedValue::Blob(vec![7u8; 8])),
            ("ext", TypedValue::Null),
        ],
        &["model_id", "model_version", "term"],
    );
}

fn seed_dictionary_row(est: &Estate, term_id: i64, term: &str, models: i64) {
    upsert_row(
        est,
        TERM_DICTIONARY,
        vec![
            ("term_id", TypedValue::Int(term_id)),
            ("term", text(term)),
            ("models", TypedValue::Int(models)),
        ],
        &["term_id"],
    );
}

fn seed_payload_row(est: &Estate, model_id: i64, term_id: i64) {
    upsert_row(
        est,
        TERM_PAYLOAD,
        vec![
            ("model_id", TypedValue::Int(model_id)),
            ("term_id", TypedValue::Int(term_id)),
            ("vector", TypedValue::Blob(vec![1u8; 8])),
        ],
        &["model_id", "term_id"],
    );
}

/// The first vector the fixture classes as `Preserved`.
fn first_preserved(vectors: &[Vector]) -> &Vector {
    vectors
        .iter()
        .find(|v| v.classification == "Preserved")
        .expect("fixture has a Preserved vector")
}

/// The classification and reason a row gets on a fresh estate. Used as the expected
/// answer when a row's bytes are what the test controls.
fn fresh_classification(model_id: &str, model_version: &str, counts: &[u8]) -> String {
    let est = open_estate("fresh");
    seed_counts(&est, model_id, model_version, counts.to_vec());
    let report = est
        .store
        .inspect_retired_legacy_counts()
        .expect("inspect a one-row estate");
    let obs = must_find(&report, model_id, model_version);
    format!("{:?}/{:?}", obs.classification, obs.reason)
}

/// Rewrites one column of one reference row through a raw SQLite connection. The
/// owner cannot write an undecodable value, so the corruption goes around it.
fn corrupt_reference(est: &Estate, content_id: &str, column: &str, value: rusqlite::types::Value) {
    let connection = persistence_kit::sqlite_open_v2(&est.path, rusqlite::OpenFlags::default())
        .expect("raw SQLite connection")
        .expect("open raw connection");
    let sql = format!("UPDATE {REFERENCES} SET {column} = ?1 WHERE content_id = ?2");
    let changed = connection
        .execute(&sql, rusqlite::params![value, content_id])
        .expect("corrupt the reference row");
    assert_eq!(
        changed, 1,
        "exactly one reference row is named {content_id}"
    );
}

fn raw_count(est: &Estate, table: &str) -> usize {
    est.base.row_store().count(table, None).expect("raw count")
}

/// The text of a caught panic payload.
fn panic_text(payload: Box<dyn std::any::Any + Send>) -> String {
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|text| text.to_string()))
        .unwrap_or_default()
}

/// The fixture's malformed-frame group must cover bounds, truncation, non-finite
/// values, UTF-8, ordering, duplicates, dense indices and trailing bytes. Eight is the
/// floor for those eight groups; a smaller fixture cannot cover them.
const MIN_MALFORMED_VECTORS: usize = 8;

/// Lowercase hex, the form `magic_hex` takes.
fn hex_lower(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The magic the stock retired frame of each owned class must carry: `RICT` and `LSAC`.
fn stock_frame_magic(classification: &str) -> Option<&'static str> {
    match classification {
        "OwnedRetiredRI" => Some("52494354"),
        "OwnedRetiredLSA" => Some("4c534143"),
        _ => None,
    }
}

fn reason_variant(label: &str) -> corpus_kit::CorpusCountsUpgradeReason {
    use corpus_kit::CorpusCountsUpgradeReason::*;
    match label {
        "StockRetiredRI" => StockRetiredRI,
        "StockRetiredLSA" => StockRetiredLSA,
        "CurrentGeneration" => CurrentGeneration,
        "UnsupportedIdentity" => UnsupportedIdentity,
        "UnsupportedFormat" => UnsupportedFormat,
        "Sentinel" => Sentinel,
        "SeedMismatch" => SeedMismatch,
        "IdentityMismatch" => IdentityMismatch,
        "MalformedFrame" => MalformedFrame,
        "ReferencesPresent" => ReferencesPresent,
        _ => panic!("unknown reason {label}"),
    }
}

/// Asserts a typed fatal error: `StoreUnavailable` whose message names the phase and the
/// key. The phase and key tokens are the contract this file checks, not the wording.
fn expect_fatal_phase<T: std::fmt::Debug>(
    result: Result<T, CorpusKitError>,
    phase: &str,
    model_id: &str,
    model_version: &str,
) {
    match result {
        Err(CorpusKitError::StoreUnavailable(message)) => {
            assert!(
                message.contains(phase),
                "the fatal error must name the `{phase}` phase: {message}"
            );
            assert!(
                (message.contains(model_id) && message.contains(model_version))
                    // A failed initial table scan cannot know a row's key yet.
                    || (phase == "read" && message.contains("all generations")),
                "the fatal error must name the key {model_id}@{model_version}: {message}"
            );
        }
        other => panic!("expected StoreUnavailable naming the `{phase}` phase, got {other:?}"),
    }
}

mod shared_fixture;
mod estate;
mod probe;
mod probe_storage;
mod seeding;
mod raw_reads;
use shared_fixture::*;
use estate::*;
use probe::*;
use probe_storage::*;
use seeding::*;
use raw_reads::*;

mod shared_vectors;
mod inspect;
mod delete_without_references;
mod references_gate;
mod exact_key_isolation;
mod inspect_delete_races;
mod typed_fatal_failures;
