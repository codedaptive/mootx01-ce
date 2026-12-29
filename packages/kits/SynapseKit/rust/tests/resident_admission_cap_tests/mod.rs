//! Resident float-index admission cap tests for the Rust VectorStore.
//!
//! The gate charges a `ResidentMemoryLedger` (PERSISTENCEKIT_SPEC I-22a).
//! Every test here hands its stores a private ledger, so no test moves the
//! process-wide `ResidentMemoryLedger::shared()` the rest of the suite charges.
//!
//! Covers the behaviours:
//!
//!   (a) OVER-CAP: a tiny Bytes cap causes the float index to be refused,
//!       bumps the refusal count, and still returns correct query results from
//!       the table-scan fallback path.
//!
//!   (b) UNDER-CAP: a generous cap admits the index; the index IS resident,
//!       refusal count stays zero, and results are identical to (a). Asserting
//!       result identity between the resident and scan paths is the strongest
//!       single assertion here.
//!
//!   (c) UNBOUNDED overrides: the Unbounded case must admit an estate that the
//!       tiny Bytes(1) cap would refuse. This is the explicit opt-out.
//!
//!   (d) PROJECTION LITERALS: the projection formula must produce specific byte
//!       values for recordCount=10_000 at stride=1_536 (dim=384, float32), so
//!       divergence shows up as a test failure rather than silence.
//!
//!   (e) ONE CAP FOR TWO STORES: two stores on one ledger whose cap fits one
//!       index; the second is refused and answers from the table scan.
//!
//!   (f) RELEASE ON DROP OF THE INDEX: once the first store's index is dropped,
//!       the second admits.
//!
//!   (g) RELEASE ON DROP OF THE STORE: a dropped store leaves nothing charged.
//!
//!   (h) NO LEAK: invalidate-and-rebuild cycles leave exactly one charge.
//!
//!   (i) UNBUILT BUILD RELEASES: a build that reserves but does not cache an
//!       index (its full fetch fails, or finds no rows) leaves nothing charged.
//!
//! WHY TINY EXPLICIT CAPS NOT SYSTEM FRACTIONS:
//!   A SystemFraction(0.25) cap on a test machine with several GiB of RAM
//!   resolves to several hundred megabytes — far above any projection from the
//!   small corpora used in integration tests. It can never trip. A tiny
//!   Bytes(1) cap trips immediately and exercises the identical admission
//!   branch in milliseconds without allocating real multi-gigabyte estates.

mod projection_store;
mod full_fetch_fault_row_store;
mod full_fetch_fault_storage;
mod cap_admission;
mod projection_admitted;
mod projection_refused;
mod shared_ledger;
mod fetch_fault_release;

use projection_store::*;
use full_fetch_fault_row_store::*;
use full_fetch_fault_storage::*;

use persistence_kit::predicate::{OrderClause, StoragePredicate};
use persistence_kit::{
    inmemory::InMemoryStorage, AuditLog, BackendConfiguration, BlobStore, EstateConfiguration,
    IsolationLevel, ResidentIndexBudget, ResidentMemoryLedger, RowHandle, RowStore,
    SchemaDeclaration, SchemaKitRenameOutcome, SqliteStorage, Storage, StorageError,
    StorageObserver, StorageResult, StorageRow, StorageTransaction, TypedValue,
};
use synapsekit::{engine::metric::FloatMetric, VectorPayload, VectorStore};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

const MODEL: &str = "admission-model";
const FILED_AT: i64 = 1_700_000_000;

// ─────────────────────────────────────────────────────────────────────────────
// Helpers
// ─────────────────────────────────────────────────────────────────────────────

/// A private ledger whose cap is `budget`, leaked to the `'static` lifetime
/// the store's ledger handle takes. Physical memory `None` means a
/// SystemFraction budget resolves to no cap; the tests use Bytes and Unbounded.
fn private_ledger(budget: ResidentIndexBudget) -> &'static ResidentMemoryLedger {
    Box::leak(Box::new(ResidentMemoryLedger::new(budget, None)))
}

/// Open a VectorStore backed by InMemoryStorage, charging `ledger`.
/// The HNSW activation threshold is left at the default (5_000) so tests
/// below that count use the brute-force exact path.
fn store_on_ledger(ledger: &'static ResidentMemoryLedger) -> VectorStore {
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
    VectorStore::open(storage)
        .expect("VectorStore::open must succeed on InMemory")
        .with_resident_memory_ledger(ledger)
}

/// Open a VectorStore charging a private ledger whose cap is `budget`.
fn store_with_budget(budget: ResidentIndexBudget) -> VectorStore {
    store_on_ledger(private_ledger(budget))
}

/// Insert a slice of (item_id, float vector) pairs under the given model.
fn add_floats(store: &VectorStore, items: &[(&str, Vec<f32>)], model: &str) {
    for (item_id, floats) in items {
        let payload = VectorPayload::from_f32(floats);
        store
            .add_payload(item_id, 0, &payload, model, "1", FILED_AT)
            .expect("add_payload must not fail");
    }
}

/// Small deterministic corpus with unambiguous nearest ordering.
/// Probe [1, 0] → item "near" ([0.9, 0.1]) is nearest; "far" ([-1, -1]) is farthest.
fn corpus() -> Vec<(&'static str, Vec<f32>)> {
    vec![
        ("near", vec![0.9_f32, 0.1]),
        ("mid", vec![0.5_f32, 0.5]),
        ("far", vec![-1.0_f32, -1.0]),
    ]
}

// ─────────────────────────────────────────────────────────────────────────────
// Behaviours (e)–(h): one ledger shared by several stores
// ─────────────────────────────────────────────────────────────────────────────
//
// Three dim-2 float32 rows per store (stride 8, below the HNSW threshold):
// each index projects 3 × (8 + 2_000) = 6_024 bytes, so a cap of 6_024 fits
// exactly one index.

/// Projection of one store's index over `corpus()`.
const ONE_INDEX_BYTES: u64 = 3 * (2 * 4 + 2_000);

fn query(store: &VectorStore) -> Vec<synapsekit::VectorMatch> {
    store
        .find_nearest_float(&[1.0_f32, 0.0], MODEL, 3, FloatMetric::Cosine)
        .expect("find_nearest_float")
}
