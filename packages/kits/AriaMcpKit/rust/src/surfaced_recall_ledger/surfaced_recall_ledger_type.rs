//! `SurfacedRecallLedger`: the session's map of surfaced drawer ids.

use std::collections::HashMap;
use std::sync::Mutex;

use super::LedgerEntry;

/// Session-scoped ledger of drawer ids that were returned to the AI client
/// by `moot_memory_search`. Thread-safe via internal `Mutex`.
///
/// Use `record_surfaced` after a `moot_memory_search` call.
/// Use `note_usage` from a dereference verb to trigger the reward mark.
#[derive(Debug, Default)]
pub struct SurfacedRecallLedger {
    // map: drawer_id → LedgerEntry (last surfaced_at wins on duplicates)
    pub(super) inner: Mutex<HashMap<String, LedgerEntry>>,
}
