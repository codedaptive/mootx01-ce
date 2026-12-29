// brain/fact_extraction_duty/fact_extraction_batch_result.rs — the counts of
// one fact-extraction batch.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FactExtractionBatchResult {
    pub completed_sources: usize,
    pub facts_filed: usize,
    pub candidates_rejected: usize,
    pub skipped_sources: usize,
    pub failed_sources: usize,
    pub chunks_processed: usize,
    pub scanned_sources: usize,
    pub deferred_sources: usize,
    pub inapplicable_sources: usize,
    pub rejected_sources: usize,
    /// Sources whose publication was refused because their access policy or
    /// provenance changed while the model ran
    /// (`FactDerivationAdapter::SOURCE_CHANGED_DURING_EXTRACTION`). Each keeps
    /// its extraction debt and is re-inferred on a later pass.
    pub refused_sources: usize,
    pub made_progress: bool,
}
