//! `SpanInfo`: one span ready for serialisation.

/// A span dict ready for serialisation (before UTF-8 byte offset attachment).
#[derive(Debug, Clone)]
pub struct SpanInfo {
    pub atom_id: usize,
    pub start: usize,
    pub end: usize,
    pub kind: String,
    pub speaker: Option<String>,
    pub dependencies: Vec<usize>,
    pub hard_required: bool,
}
