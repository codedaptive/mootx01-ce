// drain_writes.rs: `DrainWrites`, the index writes a queue-drain batch parks, and
// `DrainWrites::for_batch`, the empty parked writes a batch starts from.

use super::*;

/// Index writes a queue-drain batch parks while it prepares each job, so the
/// whole claimed batch lands in one keyword transaction and one vector and
/// coverage call (`flush_drain_writes`) instead of a durable commit per
/// record. Preparation runs its own storage writes job by job; the parked
/// writes are flushed once preparation has finished, so the keyword
/// transaction never stays open across them.
pub(crate) struct DrainWrites {
    /// The drain batch's instant (the MAX of its jobs' submission times). Every
    /// coverage mark the batch makes is stamped with it, whether parked for
    /// `flush_drain_writes` (whole-content units) or written immediately by
    /// `prepare_index_record` (token-window passage units, which are never
    /// parked). Crate-internal drain state, not a stored or cross-port type:
    /// Swift's drain carries the same instant as `batchNow`.
    pub(crate) batch_now_millis: i64,
    /// The claim set the drain registered at the batch instant, before any of
    /// its coverage writes. `prepare_index_record` registers nothing under a
    /// drain and writes a slot's float row only while this set holds the
    /// slot's lane-1 key, parked or not.
    pub(crate) claimed: BTreeSet<VectorRepresentationKey>,
    /// (content id, posting key, tokens) in preparation order.
    pub(crate) keywords: Vec<(String, String, Vec<String>)>,
    /// Vector payload rows for the batch.
    pub(crate) rows: Vec<VectorPayloadInput>,
    /// (content id, model id, basis digest) coverage marks for the batch.
    pub(crate) covered: Vec<(String, String, String)>,
    /// The batch's checkpoints, read once before the per-record loop
    /// (`Some` = checkpointed, `None` = confirmed never indexed). A content id
    /// absent from the map has no pre-read state and `prepare_index_record`
    /// reads it live; a remove job drops its id from the map so a later job
    /// for that content sees the state the remove left.
    pub(crate) index_states: std::collections::HashMap<String, Option<CorpusIndexState>>,
}

impl DrainWrites {
    /// Empty parked writes for one drain batch stamped at `batch_now_millis`,
    /// under the claim set the batch registered.
    pub(crate) fn for_batch(
        batch_now_millis: i64,
        claimed: BTreeSet<VectorRepresentationKey>,
    ) -> Self {
        Self {
            batch_now_millis,
            claimed,
            keywords: Vec::new(),
            rows: Vec::new(),
            covered: Vec::new(),
            index_states: std::collections::HashMap::new(),
        }
    }
}
