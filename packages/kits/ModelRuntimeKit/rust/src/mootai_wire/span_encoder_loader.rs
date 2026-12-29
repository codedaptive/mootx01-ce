use std::sync::Arc;
use crate::compile_ahead::CompileAheadQueue;
use crate::{HostedSpanEncoder, ModelComputeUnit, ModelHostError, ModelHostLoaders, SpanEncoderLoader};
use super::compiling_ahead_by_model::compiling_ahead_by_model;

pub fn span_encoder_loader(load: impl Fn(&str, ModelComputeUnit) -> Result<Arc<dyn HostedSpanEncoder>, ModelHostError>
    + Send + Sync + 'static) -> SpanEncoderLoader {
    span_encoder_loader_on(load, CompileAheadQueue::shared())
}

pub fn span_encoder_loader_on(load: impl Fn(&str, ModelComputeUnit) -> Result<Arc<dyn HostedSpanEncoder>, ModelHostError>
    + Send + Sync + 'static, queue: Arc<CompileAheadQueue>) -> SpanEncoderLoader {
    compiling_ahead_by_model(Arc::new(load), queue, |model, loader| {
        let mut loaders = ModelHostLoaders::default();
        loaders.span_encoders.insert(model.into(), loader);
        loaders
    })
}
