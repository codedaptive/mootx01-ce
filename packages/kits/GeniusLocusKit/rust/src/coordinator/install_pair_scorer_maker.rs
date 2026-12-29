use super::*;

impl EstateCoordinator {
    pub fn install_pair_scorer_maker(&self, maker: Option<crate::PairScorerMaker>) {
        *self.pair_scorer_maker.borrow_mut() = maker;
    }
}
