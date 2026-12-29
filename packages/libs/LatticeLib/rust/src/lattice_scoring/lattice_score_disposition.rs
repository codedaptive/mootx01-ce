// lattice_scoring/lattice_score_disposition.rs — LatticeScoreDisposition, the outcome of a score.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LatticeScoreDisposition { Scored, Abstained, Partial, Unsupported }
