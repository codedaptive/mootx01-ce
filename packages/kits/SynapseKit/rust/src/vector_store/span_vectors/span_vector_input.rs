//! `SpanVectorInput`: one span of an item's span set.

/// One span to persist through `VectorStore::write_span_vectors`.
///
/// `int8` and `scale` come straight from `int8_vec::quantize` over the
/// encoder's L2-normalised span vector. `start_word`/`end_word` are the
/// half-open word bounds `[start_word, end_word)` of the span in the
/// product's word split, kept so the composer can render the evidence
/// snippet without re-spanning. `content_version` is the drawer's
/// FNV-1a64 of the drawer content at encode time; a later content write changes it, which
/// is how a stale span set is recognised.
#[derive(Debug, Clone, PartialEq)]
pub struct SpanVectorInput {
    /// Span index within the item (0-based, in span order). Stored as
    /// `vector_index`; unique within one write.
    pub index: u32,
    /// Quantised coefficients, exactly `dim` entries.
    pub int8: Vec<i8>,
    /// Per-vector dequantisation scale (`int8_vec::quantize` output).
    pub scale: f32,
    /// First word of the span (inclusive).
    pub start_word: usize,
    /// End word of the span (exclusive).
    pub end_word: usize,
    /// The FNV-1a64 content version of the drawer the span was cut from.
    pub content_version: String,
}
