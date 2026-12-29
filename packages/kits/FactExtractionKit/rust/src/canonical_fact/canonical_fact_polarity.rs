use serde::{Deserialize, Serialize};

/// Semantic polarity is independent of KGAssertionKind::Contradicted, which
/// means another fact disputes this row rather than that its source negates it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CanonicalFactPolarity {
    Positive,
    Negative,
    Unknown,
}
