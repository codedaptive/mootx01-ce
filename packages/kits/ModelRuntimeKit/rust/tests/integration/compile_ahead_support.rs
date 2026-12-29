use std::sync::Arc;
use model_runtime_kit::{
    compile_ahead::CompileAheadQueue, host_error_for_walk, mootai_wire, process_policy::EngineRefusalRule, walk_under_rule,
    HostedPlacement, HostedSpanEncoder, HostedTextKind, ModelCompiledEntry, ModelComputeUnit, ModelHostError, ModelHostLoaders,
    ModelPlacements, RungFailure,
};

struct CompileAheadEncoder(HostedPlacement);

impl HostedSpanEncoder for CompileAheadEncoder {
    fn encode(&self, texts: &[String], _: HostedTextKind) -> Result<Vec<Vec<f32>>, ModelHostError> {
        Ok(texts.iter().map(|_| vec![1.0]).collect())
    }
    fn hosted_placement(&self) -> Option<HostedPlacement> { Some(self.0.clone()) }
}

pub(crate) fn span_encoder_loaders(
    rule: EngineRefusalRule,
    entry: impl Fn(ModelComputeUnit) -> ModelCompiledEntry + Send + Sync + 'static,
    attempt: impl Fn(ModelComputeUnit) -> Result<(), RungFailure<ModelHostError>> + Send + Sync + 'static,
    queue: Arc<CompileAheadQueue>,
) -> ModelHostLoaders {
    let loader = mootai_wire::span_encoder_loader_on(move |model, preferred| {
        let (_, placement) = walk_under_rule(
            model, None, preferred, &[], &ModelPlacements::default(), rule, || false, || {}, &entry, &attempt,
        ).map_err(|failure| host_error_for_walk(failure, |reason| ModelHostError::EngineRefused { model: model.into(), reason }))?;
        Ok(Arc::new(CompileAheadEncoder(HostedPlacement { unit: placement.unit, fallback_reason: placement.fallback_reason })) as Arc<dyn HostedSpanEncoder>)
    }, queue);
    let mut loaders = ModelHostLoaders::default();
    loaders.span_encoders.insert("encoder".into(), loader);
    loaders
}
