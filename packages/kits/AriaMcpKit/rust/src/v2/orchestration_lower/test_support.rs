//! Setup shared by the orchestration-lower tests: a fixed dispatch instant and
//! builders for migration plans, entries and requests.
use uuid::Uuid;

use crate::v2::orchestration::{V2ConfirmMigrationRequest, V2MigrationEntry, V2MigrationPlan, V2RunMigrationRequest};

/// A fixed dispatch instant (epoch ms): the provider never reads the wall clock.
pub(super) const TEST_NOW_MILLIS: i64 = 1_760_000_000_000;

/// One migration plan. Plans in a test differ only by name, so each one is
/// a separate candidate branch.
pub(super) fn plan(name: &str) -> V2MigrationPlan {
    V2MigrationPlan {
        name: name.to_owned(),
        room: "test-room".to_owned(),
        // The adapter parses this code and does not classify with it; "000"
        // is the value the dispatch-level confirm fixtures send.
        lattice_code: "000".to_owned(),
        embedding_model_id: "test-model".to_owned(),
        sensitivity: None,
    }
}

pub(super) fn entry(id: &str, content: &str) -> V2MigrationEntry {
    V2MigrationEntry { id: id.to_owned(), content: content.to_owned(), tags: Vec::new() }
}

/// An entry with empty content. The partition drops it from the origin and
/// reports it lost for every plan, so every plan in the run is disqualified
/// and the run names no winner.
pub(super) fn blank_entry(id: &str) -> V2MigrationEntry {
    entry(id, "")
}

pub(super) fn migration_request(entries: Vec<V2MigrationEntry>, plans: Vec<V2MigrationPlan>) -> V2RunMigrationRequest {
    V2RunMigrationRequest { corpus_name: "test-corpus".to_owned(), entries, plans, estate_id: None }
}

pub(super) fn confirm_request(winner_branch_id: Option<Uuid>, discard_branch_ids: Vec<Uuid>) -> V2ConfirmMigrationRequest {
    V2ConfirmMigrationRequest { winner_branch_id, discard_branch_ids, estate_id: None }
}
