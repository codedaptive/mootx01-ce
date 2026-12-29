use std::path::Path;

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, EncoderRuntime, PlacementUnit, SpanEncoder};

use super::SpanEncoderFactory;

impl SpanEncoderFactory {
    pub(super) fn load_runtime(
        spec: &EncoderModelSpec,
        model_dir: &Path,
        batch_size: usize,
        threads: usize,
        runtime: EncoderRuntime,
        allocation: Option<crate::runtime_accounting::RuntimeModelAllocationLease>,
        unit: PlacementUnit,
    ) -> Result<Box<dyn SpanEncoder>, EncoderError> {
        match runtime {
            EncoderRuntime::Onnx => Self::load_onnx(spec, model_dir, batch_size, threads, allocation, unit),
        }
    }

    /// Wrap `inference` as the encoder for `spec`, accounted when asked.
    #[cfg(feature = "onnx")]
    fn finish(
        spec: &EncoderModelSpec,
        inference: Box<dyn corpus_kit::encoder::SpanInference>,
        batch_size: usize,
        threads: usize,
        allocation: Option<crate::runtime_accounting::RuntimeModelAllocationLease>,
    ) -> Result<Box<dyn SpanEncoder>, EncoderError> {
        use corpus_kit::encoder::ProviderSpanEncoder;

        use crate::runtime_accounting::RuntimeAccountedSpanEncoder;

        let encoder: Box<dyn SpanEncoder> =
            Box::new(ProviderSpanEncoder::new(spec.clone(), inference, batch_size).with_threads(threads));
        Ok(match allocation {
            Some(allocation) => Box::new(RuntimeAccountedSpanEncoder::new(encoder, allocation)),
            None => encoder,
        })
    }

    /// ONNX Runtime: the fp16 fixed-shape graphs under
    /// `<model_dir>/<artifact>/` with the tokenizer over `vocab.txt`.
    #[cfg(feature = "onnx")]
    fn load_onnx(
        spec: &EncoderModelSpec,
        model_dir: &Path,
        batch_size: usize,
        threads: usize,
        allocation: Option<crate::runtime_accounting::RuntimeModelAllocationLease>,
        unit: PlacementUnit,
    ) -> Result<Box<dyn SpanEncoder>, EncoderError> {
        let inference = crate::onnx_span_inference::OnnxSpanInference::load(spec, model_dir, unit)?;
        Self::finish(spec, Box::new(inference), batch_size, threads, allocation)
    }

    /// This build carries no ONNX Runtime seam.
    #[cfg(not(feature = "onnx"))]
    fn load_onnx(
        spec: &EncoderModelSpec,
        _model_dir: &Path,
        _batch_size: usize,
        _threads: usize,
        _allocation: Option<crate::runtime_accounting::RuntimeModelAllocationLease>,
        _unit: PlacementUnit,
    ) -> Result<Box<dyn SpanEncoder>, EncoderError> {
        Err(EncoderError::ModelUnavailable(format!(
            "{}: this build carries no ONNX Runtime seam (onnx feature off)",
            spec.model_id
        )))
    }
}
