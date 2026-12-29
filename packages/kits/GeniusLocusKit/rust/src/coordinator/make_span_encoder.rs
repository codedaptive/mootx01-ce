use super::*;

impl EstateCoordinator {
    pub(super) fn make_span_encoder(
        &self,
        spec: &corpus_kit::encoder::EncoderModelSpec,
        unit: corpus_kit::encoder::PlacementUnit,
        dir: &Path,
        batch: usize,
        threads: usize,
    ) -> Result<Arc<dyn SpanEncoder>, corpus_kit::encoder::EncoderError> {
        if let Some(maker) = self.span_encoder_maker.borrow().as_ref() {
            return maker(spec, unit, dir, batch);
        }
        match &self.runtime_accounting_context {
            Some(context) => SpanEncoderFactory::make_with_batch_and_runtime_accounting(spec, dir, batch, threads, context, unit),
            None => SpanEncoderFactory::make_with_batch(spec, dir, batch, threads, unit),
        }
        .map(Arc::from)
    }
}
