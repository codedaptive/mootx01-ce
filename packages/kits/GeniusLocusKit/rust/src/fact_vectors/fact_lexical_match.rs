// fact_vectors/fact_lexical_match.rs — a fact scored by the lexical read.

use serde::{Deserialize, Serialize};
/// A fact scored by the lexical read `facts_matching_text`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FactLexicalMatch {
    /// The fact's id.
    pub fact_id: String,
    /// The drawer the fact was drawn from, `""` for an unanchored fact.
    pub source_drawer_id: String,
    /// The BM25 score (CorpusKit `BM25Index`, the quantised impact sum).
    pub score: f64,
}
