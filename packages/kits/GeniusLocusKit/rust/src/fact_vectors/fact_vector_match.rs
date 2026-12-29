// fact_vectors/fact_vector_match.rs — a fact scored by a vector read.

use serde::{Deserialize, Serialize};
use super::FactHalf;
/// A fact scored by a vector read, with its triple and source drawer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FactVectorMatch {
    /// The fact's id.
    pub fact_id: String,
    /// The fact's subject.
    pub subject: String,
    /// The fact's predicate.
    pub predicate: String,
    /// The fact's object.
    pub object: String,
    /// The drawer the fact was drawn from, `""` for an unanchored fact.
    pub source_drawer_id: String,
    /// The best score over the fact's pairs (see the module header).
    pub score: f32,
    /// The half of THIS fact that produced `score`.
    pub half: FactHalf,
}
