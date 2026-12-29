use serde::{Deserialize, Serialize};

/// One of the nine actions the substrate supports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Verb {
    Capture,
    Reanchor,
    Mutate,
    Withdraw,
    Expunge,
    Recall,
    Propose,
    Associate,
    Learn,
}

#[cfg(test)]
#[path = "verb_tests.rs"]
mod tests;
