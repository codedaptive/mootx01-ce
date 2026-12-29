//! `LedgerEntry`: one surfaced drawer id and when it was surfaced.

/// One entry in the ledger: the wall-clock time (seconds since Unix epoch)
/// when the drawer was surfaced to the client.
#[derive(Debug, Clone)]
pub struct LedgerEntry {
    /// The drawer id that was surfaced.
    pub drawer_id: String,
    /// Wall-clock time (seconds since Unix epoch, i64) when the drawer was
    /// surfaced by `moot_memory_search`. `note_usage` derives the 30-day
    /// retention window from it.
    pub surfaced_at_secs: i64,
}
