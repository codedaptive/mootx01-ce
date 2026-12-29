// fact_vectors/retired_fact_sweep_page.rs — one page of the paged reindex retired-fact sweep.
/// One page of the paged reindex retired-fact sweep
/// (`sweep_retired_fact_vector_page`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RetiredFactSweepPage {
    /// Holders on this page whose rows were deleted and whose bit 14 was
    /// cleared.
    pub reclaimed: usize,
    /// The last holder id this page read, failed deletes included: pass it
    /// as the next page's `after_fact_id`. `None` when the page was empty, so
    /// every holder has been walked (or there is no vector store).
    pub next_cursor: Option<String>,
}
