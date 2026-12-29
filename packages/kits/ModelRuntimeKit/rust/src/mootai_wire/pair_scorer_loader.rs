use std::sync::Arc;
use crate::compile_ahead::CompileAheadQueue;
use crate::{HostedPairScorer, ModelComputeUnit, ModelHostError, ModelHostLoaders, PairScorerLoader};
use super::compiling_ahead_by_model::compiling_ahead_by_model;

pub fn pair_scorer_loader(load: impl Fn(&str, ModelComputeUnit) -> Result<Arc<dyn HostedPairScorer>, ModelHostError>
    + Send + Sync + 'static) -> PairScorerLoader {
    pair_scorer_loader_on(load, CompileAheadQueue::shared())
}

pub fn pair_scorer_loader_on(load: impl Fn(&str, ModelComputeUnit) -> Result<Arc<dyn HostedPairScorer>, ModelHostError>
    + Send + Sync + 'static, queue: Arc<CompileAheadQueue>) -> PairScorerLoader {
    compiling_ahead_by_model(Arc::new(load), queue, |model, loader| {
        let mut loaders = ModelHostLoaders::default();
        loaders.pair_scorers.insert(model.into(), loader);
        loaders
    })
}
