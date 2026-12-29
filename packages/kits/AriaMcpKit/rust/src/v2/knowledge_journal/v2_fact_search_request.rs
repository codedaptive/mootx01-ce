//! `V2FactSearchRequest`: the `moot_fact_search` arguments.

use locus_kit::fact_query::{FactQuery, KGFactReviewState};
use uuid::Uuid;

/// `review_state` is the `filter` argument (contract 2.0.0 C17): `provisional`
/// or `accepted` facts only, the fact form of memory search's `unconfirmed` /
/// `userConfirmed`. On the canonical path it is also carried in the query.
#[derive(Debug, Clone, PartialEq, Eq)] pub struct V2FactSearchRequest {
    pub canonical_query: Option<FactQuery>, pub query: Option<String>, pub subject: Option<String>, pub predicate: Option<String>, pub object: Option<String>, pub limit: usize, pub estate_id: Option<Uuid>, pub review_state: Option<KGFactReviewState>,
    /// The first-party provider's exact source and subject selectors: literal,
    /// case-sensitive equality on the fact's `source_drawer_id` and `subject`
    /// (`Some("")` on the source selector selects sourceless facts). `decode` always leaves both
    /// `None`; the public grammar never supplies them.
    pub source_id_exact: Option<String>, pub subject_exact: Option<String>,
}
