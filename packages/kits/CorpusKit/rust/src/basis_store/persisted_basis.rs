// persisted_basis.rs: `PersistedBasis`, one trained basis with the metadata that keys and dates it.

/// A persisted trained-basis row: the serialized blob plus the metadata that
/// keys and dates it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistedBasis {
    /// The provider model_id the basis was trained for.
    pub model_id: String,
    /// The provider model_version the basis was trained for.
    pub model_version: String,
    /// The serialized basis blob (all parts reassembled into one Vec).
    pub basis: Vec<u8>,
    /// When the basis was last (re)trained, in Unix seconds (the caller's `now`). Stored as
    /// a timestamp at the SQLite layer; the write path converts seconds to milliseconds.
    pub trained_at_secs: i64,
    /// How many chunks the basis was trained on (staleness anchor).
    pub trained_chunk_count: usize,
}
