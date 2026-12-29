use super::*;

/// A fact's review state (contract 2.0.0 C17), read from
/// `KGFact::is_provisional`: an extracted fact is provisional until the user
/// accepts it; every other stored fact is accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
pub enum KGFactReviewState { Provisional, Accepted }
