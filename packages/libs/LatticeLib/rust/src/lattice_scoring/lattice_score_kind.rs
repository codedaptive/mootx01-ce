// lattice_scoring/lattice_score_kind.rs — LatticeScoreKind, the form of a raw score.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LatticeScoreKind { Sigmoid, Logit }
