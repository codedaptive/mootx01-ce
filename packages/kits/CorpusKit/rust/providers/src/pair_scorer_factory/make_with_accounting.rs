//! `PairScorerFactory::make_with_accounting`: the directory and vocabulary
//! checks every build runs.

use std::path::Path;

use corpus_kit::encoder::{CrossEncoderProfile, EncoderError, EncoderRuntime, PairScorer, PlacementUnit};

use super::PairScorerFactory;

impl PairScorerFactory {
    pub(super) fn make_with_accounting(
        profile: &CrossEncoderProfile,
        model_dir: &Path,
        batch_size: usize,
        runtime: EncoderRuntime,
        accounting: Option<&crate::runtime_accounting::RuntimeModelAccountingContext>,
        unit: PlacementUnit,
    ) -> Result<Box<dyn PairScorer>, EncoderError> {
        if !model_dir.is_dir() {
            return Err(EncoderError::ModelUnavailable(format!(
                "{}: no such directory",
                model_dir.display()
            )));
        }
        crate::span_encoder_factory::verify_vocabulary(model_dir, &profile.tokenizer_hash)?;
// Charged before the model loads: a program the admission ledger refuses
// is never loaded. The lease releases itself if the load below fails.
        let allocation = accounting.map(|context| context.reserve(&profile.model_id, model_dir)).transpose()?;
        Self::load_runtime(profile, model_dir, batch_size, runtime, allocation, unit)
    }
}
