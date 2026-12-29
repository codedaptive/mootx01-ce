// fact_vectors/fact_vector_page.rs — one page of the paged reindex fact pass.
/// One page of the paged reindex fact pass
/// (`encode_owed_fact_vector_page`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FactVectorPage {
    /// Facts on this page whose two rows were written and whose bit 14 was set.
    pub encoded: usize,
    /// The last fact id this page read, failed facts included: pass it as
    /// the next page's `after_fact_id`. `None` when the page was empty, so
    /// the whole fact debt has been walked (or there is no vector store or
    /// encoder to pay it with).
    pub next_cursor: Option<String>,
}
