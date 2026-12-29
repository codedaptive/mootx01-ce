// fact_vectors/fact_half.rs — which half of a fact produced a score.

use serde::{Deserialize, Serialize};
/// Which half of a fact produced a score. Serialised `"subject"` / `"body"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FactHalf {
    /// `vector_index` 0: the fact's subject.
    Subject,
    /// `vector_index` 1: the fact's predicate and object.
    Body,
}

impl FactHalf {
    /// The half stored at `index`, or `None` for any other index.
    pub fn from_vector_index(index: u32) -> Option<FactHalf> {
        match index {
            0 => Some(FactHalf::Subject),
            1 => Some(FactHalf::Body),
            _ => None,
        }
    }

    /// The wire name: `"subject"` or `"body"`.
    pub fn as_str(&self) -> &'static str {
        match self {
            FactHalf::Subject => "subject",
            FactHalf::Body => "body",
        }
    }
}
