use super::Pooling;

/// One `encoder_models` row (ENCODER_RERANK_CONTRACT §2, §7). The registry
/// row IS the encoder contract: everything the factory needs to load the
/// model and everything the spanner needs to cut spans lives here, so the
/// recall stage, the duty and the upgrade read one row and agree.
/// `model_id` is `<model>-w<window_words>`; the span window is part of the
/// identity because a different window is a different index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncoderModelRow {
    /// `<model>-w<window_words>`, e.g. `minilm-l6-v2-w60`. Primary key.
    pub model_id: String,
    /// The weights revision; a weights change is a new version and a re-index.
    pub model_version: String,
    /// Embedding dimension (384 for all-MiniLM-L6-v2).
    pub dim: i64,
    /// Prefix applied to queries before encoding; "" when the card has none.
    pub query_prefix: String,
    /// Prefix applied to documents (spans) before encoding; "" when none.
    pub doc_prefix: String,
    /// Pooling over token states.
    pub pooling: Pooling,
    /// sha256 hex of the vendored vocab file; the factory refuses a model
    /// whose vocab does not hash to this.
    pub tokenizer_hash: String,
    /// Span window in words.
    pub window_words: i64,
    /// Overlap divisor: 2 = half overlap (step = window / 2).
    pub overlap_divisor: i64,
    /// Cap on spans per drawer (32); the spanner widens the step to fit.
    pub max_spans: i64,
    /// The model's maximum sequence length in tokens.
    pub max_sequence: i64,
    /// The i64 bitmap read from and written to the `is_active` column.
    /// Assigned bits: bit 0 = active (`ACTIVE_FLAG`, this row is the
    /// configured model on this device). Every other bit is reserved; bit 63
    /// is never assigned. Read the active bit through `is_active()`.
    pub state_bitmap: i64,
}
