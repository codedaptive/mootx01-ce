// corpus_path_reason.rs: `CorpusPathReason`, why a retrain slot took the corpus path.

/// Why a particular retrain slot fell back to the full corpus path instead of
/// using the maintained-counts shortcut. Recorded per modelID in the engine's
/// `training_path_decisions` seam so tests can assert the BRANCH, not just
/// the digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CorpusPathReason {
    /// The slot is untrained (empty basis digest) or no persisted basis row
    /// exists for the provider key — a first training, forced or not. The
    /// counts path cannot restore around a basis that is not there. In the
    /// attached engine it is also the label of a corpus-path job that reached
    /// publication with no recorded reason (a counts-path attempt that failed
    /// with an error).
    FirstTrain,
    /// The provider's maintained counts cannot be restored. In the attached
    /// engine: no counts row under the current (model_id, model_version) key,
    /// the empty invalidation sentinel, or a counts frame written by another
    /// codec version (`restore_misses`); an established slot with such a miss
    /// is retrained from the corpus whether or not the train is forced. In the
    /// standalone `Corpus`: no in-memory counts state for the slot, or a
    /// `restore_counts_into` that returns `false` (the same three misses).
    NoCountsRow,
    /// The provider's `finalize_from_counts()` returned `false` — counts-only
    /// basis derivation is not supported for this provider type (LSA).
    NotCountsCapable,
    /// The provider's `counts_delta_fold_safe()` returned `false` (RI). Used
    /// only by the ATTACHED engine (`CorpusContentEngine`), where the guard
    /// checks the property alone: it fires whether or not any reference delta
    /// is pending, so a non-fold-safe provider whose counts restore never takes
    /// the counts path, even with an empty delta. The standalone `Corpus`
    /// reports `FoldOrderProvenanceUnknown` for the same property instead.
    DeltaNotFoldSafe,
    /// The provider's accumulation is order-sensitive and the maintained counts'
    /// fold-order provenance cannot be proven equal to the canonical training order
    /// (standalone RI: live counts fold in ingest-arrival order; from-scratch trains
    /// in active-chunk order). Used exclusively by the STANDALONE path (Corpus).
    FoldOrderProvenanceUnknown,
    /// trainedChunkCount + |pending| != |activeIDs|: the counts snapshot plus
    /// outstanding deltas do not cover the full active population. A removed or
    /// revised identity broke the additive chain; the corpus path heals it.
    PopulationMismatch,
    /// A pending reference's contentID could not be resolved by the source. The
    /// counts path discards the attempt; the corpus path immediately heals by
    /// deleting all refs and re-publishing.
    PendingUnresolvable,
}
