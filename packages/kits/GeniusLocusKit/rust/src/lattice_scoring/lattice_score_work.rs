use super::{LatticeScoreBatch, LatticeScorerActivation};

pub(crate) struct LatticeScoreWork {
    pub(crate) activation: LatticeScorerActivation,
    pub(crate) batch: LatticeScoreBatch,
}
