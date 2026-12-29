use super::v2_compact_memory::V2CompactMemory;
use super::v2_search_answer_block::V2SearchAnswerBlock;

/// Packaged search result returned by the estate adapter. Wraps the compact
/// memory rows and an optional answer block for `answer:always|auto` modes.
/// The estate adapter runs GLKResultsPackager and anchor exclusion; the caller
/// in `execute_memory_search` renders the compact text header.
pub struct V2MemorySearchResult {
    pub rows: Vec<V2CompactMemory>,
    pub answer_block: Option<V2SearchAnswerBlock>,
    /// Names of the ranking stages that were unavailable or cut short during
    /// recall, carried verbatim from `GLKRecallResult.degraded_stages`. Drives
    /// the "retrieval: degraded — <stage>…" compact text control line, the
    /// same line the S1 surface emits via ResultComposer::control_lines.
    /// Empty = no degradation. Estate adapters pass the recall result's list.
    pub degraded_stages: Vec<String>,
    /// False when the span rerank stage is not registered, which makes the
    /// ranking lexical-only. Discrimination reads it through
    /// `recall_discrimination::dense_lane_dark` and caps a high verdict down
    /// to medium: a lexical-only ordering cannot justify high confidence.
    /// Adapters that do not know default to true, keeping ordinary behaviour.
    pub span_rerank_registered: bool,
}
