//! `RuntimeAccountedPairScorer`: a pair scorer holding its allocation lease.

use corpus_kit::encoder::{ComputePlacement, CrossEncoderProfile, EncoderError, PairScorer};

use super::RuntimeModelAllocationLease;

pub(crate) struct RuntimeAccountedPairScorer {
    base: Box<dyn PairScorer>,
    _allocation: RuntimeModelAllocationLease,
}

impl RuntimeAccountedPairScorer {
    pub(crate) fn new(base: Box<dyn PairScorer>, allocation: RuntimeModelAllocationLease) -> Self {
        Self {
            base,
            _allocation: allocation,
        }
    }
}

impl PairScorer for RuntimeAccountedPairScorer {
    fn profile(&self) -> &CrossEncoderProfile {
        self.base.profile()
    }
    fn backend(&self) -> &str {
        self.base.backend()
    }
    fn score(&self, query: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError> {
        self.base.score(query, spans)
    }
    fn compute_placement(&self) -> Option<ComputePlacement> {
        self.base.compute_placement()
    }
    fn dead_reason(&self) -> Option<String> {
        self.base.dead_reason()
    }
}
