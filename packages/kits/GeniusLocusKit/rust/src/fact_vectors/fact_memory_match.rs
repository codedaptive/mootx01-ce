// fact_vectors/fact_memory_match.rs — a drawer scored by the memories-for-fact reads.

use serde::{Deserialize, Serialize};
use super::FactHalf;
/// A drawer scored by `memories_for_fact` / `memories_for_facts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FactMemoryMatch {
    /// The drawer's id.
    pub drawer_id: String,
    /// The best score over the fact's halves against the drawer's spans.
    pub score: f32,
    /// The fact half that produced `score`.
    pub half: FactHalf,
    /// The drawer span index that produced `score`.
    pub span_index: u32,
}
