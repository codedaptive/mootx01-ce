// SpanRerankInput: one head entry handed to the stage.

/// One head entry handed to the stage: the item and its 1-based lexical rank.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpanRerankInput {
    pub item_id: String,
    pub bm25_rank: usize,
}
