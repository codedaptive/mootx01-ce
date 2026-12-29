//! The typed result of a grounded synthesis.
use super::V2CompactMemory;

#[derive(Debug, Clone, PartialEq)]
pub struct V2SynthesisData {
    pub summary: String,
    pub cues: Option<Vec<String>>,
    pub results: Vec<V2CompactMemory>,
}
