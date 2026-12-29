//! Non-resurrection tests for the vault import guard.
//!
//! Content-idempotent and tombstone-aware import, covering the deletion-state
//! variants
//! the import guard must block and the normal-update variant it must NOT block:
//!
//!   - **Cluster B (withdrawn only):** drawer moved to `Withdrawn` state (18)
//!     via the `withdraw` verb (`tombstoned_at IS NULL`). Detected by
//!     `Filter::State(State::Withdrawn)`. Re-import must not resurrect it.
//!     (Superseded/Decayed/Expired predecessors are NOT in the tombstone set —
//!     see `normal_update_not_blocked_by_tombstone_set`.)
//!
//!   - **Cluster C (erased/tombstoned):** drawer permanently erased via the
//!     `expunge` verb (`tombstoned_at IS NOT NULL`, state ≥ 32, invisible to
//!     the recall pipeline). Re-import must not resurrect it. The tombstone set
//!     therefore unions cluster C with cluster B.
//!
//! `EstateCoordinator::tombstoned_lineage_ids` covers cluster C, which
//! uses `Estate::all_drawers()` — the only scan that includes tombstoned rows.
//! `VaultBridge::existing_tombstoned_lineage_ids` unions withdrawal (B) and
//! cluster C so both deletion states are blocked while ordinary supersession
//! predecessors are transparent to the guard.

mod support;
mod tombstone_guard;
mod tombstone_normal_update;
mod hijack_guard;
mod hijack_guard_confirmed;
mod hijack_guard_restricted;
mod encode_without_corpus;
