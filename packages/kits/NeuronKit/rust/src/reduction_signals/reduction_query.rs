// reduction_signals/reduction_query.rs
//
// The `ReductionQuery` struct.

/// The query side a signal scores against: the raw query text plus its optional
/// lattice anchor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReductionQuery {
    /// The raw query text.
    pub text: String,
    /// The query's UDC lattice code, or `""` when unanchored.
    pub udc_code: String,
    /// The query's Wikidata Q-ID, or `""` when the query carries none.
    /// Together with `udc_code` this is the query's §8.3 lattice anchor.
    pub qid: String,
}
