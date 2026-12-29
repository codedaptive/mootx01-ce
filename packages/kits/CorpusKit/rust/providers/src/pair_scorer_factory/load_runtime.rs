use std::path::Path;

use corpus_kit::encoder::{CrossEncoderProfile, EncoderError, EncoderRuntime, PairScorer, PlacementUnit};

use super::PairScorerFactory;

impl PairScorerFactory {
    pub(super) fn load_runtime(
        profile: &CrossEncoderProfile,
        model_dir: &Path,
        batch_size: usize,
        runtime: EncoderRuntime,
        allocation: Option<crate::runtime_accounting::RuntimeModelAllocationLease>,
        unit: PlacementUnit,
    ) -> Result<Box<dyn PairScorer>, EncoderError> {
        match runtime {
            EncoderRuntime::Onnx => Self::load_onnx(profile, model_dir, batch_size, allocation, unit),
        }
    }

    /// Wrap `inference` as the scorer for `profile`, accounted when asked.
    #[cfg(feature = "onnx")]
    fn finish(
        profile: &CrossEncoderProfile,
        inference: Box<dyn corpus_kit::encoder::PairInference>,
        batch_size: usize,
        allocation: Option<crate::runtime_accounting::RuntimeModelAllocationLease>,
    ) -> Result<Box<dyn PairScorer>, EncoderError> {
        use corpus_kit::encoder::ProviderPairScorer;

        use crate::runtime_accounting::RuntimeAccountedPairScorer;

        let scorer: Box<dyn PairScorer> = Box::new(ProviderPairScorer::new(profile.clone(), inference, batch_size));
        Ok(match allocation {
            Some(allocation) => Box::new(RuntimeAccountedPairScorer::new(scorer, allocation)),
            None => scorer,
        })
    }

    /// ONNX Runtime: the fp16 fixed-shape graphs under
    /// `<model_dir>/<artifact>/` with the pair tokenizer over `vocab.txt`.
    #[cfg(feature = "onnx")]
    fn load_onnx(
        profile: &CrossEncoderProfile,
        model_dir: &Path,
        batch_size: usize,
        allocation: Option<crate::runtime_accounting::RuntimeModelAllocationLease>,
        unit: PlacementUnit,
    ) -> Result<Box<dyn PairScorer>, EncoderError> {
        let inference = crate::onnx_pair_inference::OnnxPairInference::load(profile, model_dir, unit)?;
        Self::finish(profile, Box::new(inference), batch_size, allocation)
    }

    /// This build carries no ONNX Runtime seam.
    #[cfg(not(feature = "onnx"))]
    fn load_onnx(
        profile: &CrossEncoderProfile,
        _model_dir: &Path,
        _batch_size: usize,
        _allocation: Option<crate::runtime_accounting::RuntimeModelAllocationLease>,
        _unit: PlacementUnit,
    ) -> Result<Box<dyn PairScorer>, EncoderError> {
        Err(EncoderError::ModelUnavailable(format!(
            "{}: this build carries no ONNX Runtime seam (onnx feature off)",
            profile.model_id
        )))
    }
}
