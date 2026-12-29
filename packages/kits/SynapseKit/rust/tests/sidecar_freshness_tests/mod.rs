//! The .vec sidecar freshness check must count the SAME row set the
//! sidecar is built from — serving-generation binary rows — not every binary
//! row in the table.
//!
//! After a shadow swap publishes, the superseded generation's rows stay in the
//! `vectors` table as 'pending-reclaim' until reclaim_superseded_generations
//! runs. The sidecar (rebuilt by publish) holds only the new serving rows. A
//! freshness check that counts all binary rows sees 2N against a sidecar
//! live_count of N and reports the sidecar stale on every open of such an
//! estate. This test pins the serving-generation predicate
//! (`sidecar_count_matches(&gen_pred, live)`) applied by the freshness count.
//!
//! The count alone cannot
//! tell a sidecar built from the previous generation apart from the current
//! one when the two generations hold the same number of rows. The sidecar
//! header carries the serving-generation stamp, and a fresh open rejects
//! a sidecar whose stamp differs from the registry even at equal counts.

mod reopen_after_publish;
mod stale_generation;

use engram_lib::Engram;
use persistence_kit::{
    BackendConfiguration, Column, EstateConfiguration, SqliteStorage, Storage, StoragePredicate,
    TypedValue,
};
use std::sync::Arc;
use synapsekit::engine::mih::MIHBandCount;
use synapsekit::{VectorKind, VectorPayload, VectorStore};
use uuid::Uuid;

const MODEL: &str = "sidecar-freshness";
const FILED_AT: i64 = 1_700_000_000;

/// Distinct fingerprints: old-i lives in block0, new-i in block3, so the two
/// generations never collide on distance and the probe (new-0) ranks the
/// serving rows unambiguously.
fn old_engram(i: u64) -> Engram { Engram::new(0x0101 << i, 0, 0, 0) }
fn new_engram(i: u64) -> Engram { Engram::new(0, 0, 0, 0x8080 << i) }

fn write(store: &VectorStore, item_id: &str, engram: &Engram) {
    store
        .add_payload(item_id, 0, &VectorPayload::from_engram(engram), MODEL, "v1", FILED_AT)
        .expect("add_payload");
}
