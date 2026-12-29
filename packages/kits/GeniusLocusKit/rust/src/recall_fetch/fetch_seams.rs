// recall_fetch/fetch_seams.rs — the registered seams the fetch reads, lent by the coordinator.

use std::sync::Arc;

use corpus_kit::CorpusContentEngine;
use synapsekit::vector_store::VectorStore;

use crate::span_rerank::SpanRerankSource;
/// The registered seams the fetch reads, lent by the coordinator.
pub struct FetchSeams<'a> {
    pub corpus: Option<&'a Arc<CorpusContentEngine>>,
    pub vector: Option<&'a Arc<VectorStore>>,
    pub span_source: Option<&'a Arc<SpanRerankSource>>,
    /// The estate's preferences table, for the chest-diversity preference;
    /// `None` (a stale handle) reads the preference unset.
    pub preferences: Option<&'a crate::estate_preference_table::EstatePreferenceTable>,
    /// Single-use test seams the coordinator consumed for this call.
    pub force_vector_hamming_error: Option<String>,
    pub force_embed_error: Option<String>,
    /// Fails the pool load with this message (`pool.getDrawers`).
    pub force_pool_get_drawers_error: Option<String>,
    /// The estate's tombstone filter: the binary lanes drop CorpusKit-tombstoned
    /// content before the cut (`binary_lane_nearest`).
    pub(crate) live: crate::live_content_filter::LiveContentFilter,
}
