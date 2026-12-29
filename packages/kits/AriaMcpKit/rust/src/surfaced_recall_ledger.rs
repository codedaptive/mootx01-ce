//! SurfacedRecallLedger — per-session record of drawer ids surfaced to the
//! AI client by `moot_memory_search`.
//!
//! The ledger is the ARIA boundary implementation of the trace-reward
//! wiring. When `moot_memory_search`
//! surfaces a drawer, its id is recorded here with the wall-clock time of the
//! recall. When a subsequent dereference verb (`moot_withdraw_memory`,
//! `moot_update_memory`, `moot_confirm_memory`, `moot_move_memory`) acts on
//! a drawer id that is present in the ledger, `note_usage` in
//! `interface_tools.rs` calls
//! `coordinator.mark_recall_used` on that id so the dreaming daemon's reward
//! sweep later assigns reward 1.0.
//!
//! Scope of "used" (surfaced, then dereferenced, in the same session):
//!   - "surfaced" = the id appeared in a `moot_memory_search` result within
//!     the current stdio session.
//!   - "used" = the same id appears in a later dereference call.
//!   - Graph verbs (`moot_link_memories`, `moot_connection_map`) are NOT
//!     dereference verbs, so a link or map over a surfaced id does not
//!     mark it used (a known read-only blind spot).
//!
//! The ledger is session-scoped (one per Dispatcher instance, i.e. one per
//! stdio connection). Entries are never pruned during the session; the memory
//! footprint is bounded by the session length × average result set size.
//! Entries carry the surfaced_at timestamp, the base of the retention window
//! that `note_usage` passes to `mark_recall_used`.
//!
//! Interior mutability: the ledger is wrapped in `Mutex` so the `Dispatcher`
//! (which takes `&self`) can mutate session state without requiring `&mut`.

mod ledger_entry;
mod surfaced_recall_ledger_impl;
mod surfaced_recall_ledger_type;

pub use ledger_entry::LedgerEntry;
pub use surfaced_recall_ledger_type::SurfacedRecallLedger;
