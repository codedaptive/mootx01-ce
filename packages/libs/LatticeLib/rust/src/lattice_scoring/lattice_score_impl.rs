// lattice_scoring/lattice_score_impl.rs — LatticeScore's constructor.

use super::{LatticeScore, LatticeScoreKind};

impl LatticeScore {
    pub fn new(code: &str, raw_score: f64, score_kind: LatticeScoreKind) -> Self {
        Self { code: code.into(), raw_score, score_kind }
    }
}
