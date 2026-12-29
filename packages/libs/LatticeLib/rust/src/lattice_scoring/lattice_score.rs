// lattice_scoring/lattice_score.rs — LatticeScore, one code's raw score.

use super::LatticeScoreKind;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LatticeScore { pub code: String, pub raw_score: f64, pub score_kind: LatticeScoreKind }
