// recall_fetch/recall_read_counts.rs — the reads one union-best recall made.
/// The reads one union-best recall made, counted at their call sites (the
/// read-count contract of RECALL-PLAN-01 § 3).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecallReadCounts {
    pub frame_scans: usize,
    pub lexical_reads: usize,
    pub query_engram_embeds: usize,
    pub binary_nearest_reads: usize,
    pub dense_nearest_reads: usize,
    pub query_embeddings: usize,
    pub tunnel_reads: usize,
    /// Frame-matched loads of the pool (the uncapped lane union).
    pub pool_loads: usize,
    /// Rows the pool load and the tie-break body read were asked for.
    pub rows_loaded: usize,
    /// Body reads of the tied rows for the content tie-break (0 or 1).
    pub tie_content_loads: usize,
    /// Late body reads in the compute stage: the cross-encoder pool, the MMR
    /// view of a `Full` recall, the returned rows of a `Structured` one.
    pub body_reads: usize,
    /// Batched engram reads (`VectorStore::vectors_for_item_ids`, index 0).
    pub engram_batch_reads: usize,
    /// Per-id vector point reads (`get_vector`). The recall makes none: the
    /// back-fill reads every engram in one batch (the contract's zero).
    pub per_id_vector_reads: usize,
    /// Dense back-fill calls and the signals each read in one payload batch.
    pub dense_fill_calls: usize,
    pub dense_fill_signal_batches: usize,
    /// Per-id payload point reads in the dense back-fill. The recall makes
    /// none: every signal reads its payloads in one batch (the contract's zero).
    pub per_id_payload_reads: usize,
    pub span_row_reads: usize,
    pub span_query_encodes: usize,
    pub rating_reads: usize,
    /// Preferences-table reads for the chest-diversity preference.
    pub preference_reads: usize,
}
