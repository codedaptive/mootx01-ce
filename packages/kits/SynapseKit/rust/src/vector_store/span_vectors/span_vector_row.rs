//! `SpanVectorRow`: one stored span row.

/// One span row read back through `VectorStore::span_vectors`. Same fields
/// as `SpanVectorInput`; a distinct type so the write shape and the read
/// shape can diverge later without an API break.
#[derive(Debug, Clone, PartialEq)]
pub struct SpanVectorRow {
    pub index: u32,
    pub int8: Vec<i8>,
    pub scale: f32,
    pub start_word: usize,
    pub end_word: usize,
    pub content_version: String,
}
