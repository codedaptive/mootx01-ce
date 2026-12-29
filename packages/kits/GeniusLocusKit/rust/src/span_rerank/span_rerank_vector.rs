// SpanRerankVector: one stored span vector as the recall stage reads it.

/// One stored span vector as the recall stage reads it: the sheet §3 span row.
/// Ranking ignores `content_version` (a stale row still ranks; the drain duty
/// replaces it); the span text accessor checks it against the drawer content.
#[derive(Debug, Clone, PartialEq)]
pub struct SpanRerankVector {
    /// Span index within the item (0-based, span order).
    pub index: u32,
    /// The int8-quantised span vector (`dim` entries, sheet §4).
    pub int8: Vec<i8>,
    /// The per-vector dequantisation scale (sheet §4: `max_i |v_i| / 127`).
    pub scale: f32,
    /// First word of the span in the item's word list (inclusive).
    pub start_word: usize,
    /// End word of the span (exclusive).
    pub end_word: usize,
    /// FNV-1a 64 version of the content the duty split into this row's spans
    /// (`span_content_version`).
    pub content_version: String,
}
