// derivation_outcome.rs: the outcome a derivation result reports.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DerivationOutcome {
    CompleteWithResults,
    CompleteEmpty,
    FilteredNegative,
    Partial,
    Rejected,
    Failed,
    Unsupported,
}
