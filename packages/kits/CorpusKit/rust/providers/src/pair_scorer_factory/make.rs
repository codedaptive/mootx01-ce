//! `PairScorerFactory`'s public entry points: the default, batched, explicit
//! runtime and accounted builds.

use std::path::Path;

use corpus_kit::encoder::{
    configured_encoder_runtime, CrossEncoderProfile, EncoderError, EncoderRuntime, PairScorer,
    PlacementUnit, DEFAULT_PAIR_BATCH_SIZE,
};

use super::PairScorerFactory;

impl PairScorerFactory {
    /// Build the scorer for `profile` from `model_dir` with the default batch.
    ///
    /// Order of checks, each with its own failure class so the one stderr
    /// line the coordinator emits names the real cause:
    /// 1. directory and `vocab.txt` present → else `ModelUnavailable`;
    /// 2. `sha256(vocab.txt) == profile.tokenizer_hash` → else `TokenizerMismatch`;
    /// 3. the configured runtime (`configured_encoder_runtime`) accepts the
    ///    asset → else `LoadFailed`; a runtime this build does not carry, or
    ///    whose library or asset is missing → `ModelUnavailable`.
    pub fn make(
        profile: &CrossEncoderProfile,
        model_dir: &Path,
    ) -> Result<Box<dyn PairScorer>, EncoderError> {
        Self::make_with_batch(profile, model_dir, DEFAULT_PAIR_BATCH_SIZE, PlacementUnit::NeuralEngine)
    }

    /// `make` with an explicit `batch_size` on the requested compute `unit`
    /// (the estate's `encoder.compute_unit` or `encoder.bulk_compute_unit`).
    pub fn make_with_batch(
        profile: &CrossEncoderProfile,
        model_dir: &Path,
        batch_size: usize,
        unit: PlacementUnit,
    ) -> Result<Box<dyn PairScorer>, EncoderError> {
        Self::make_with_accounting(profile, model_dir, batch_size, configured_encoder_runtime()?, None, unit)
    }

    /// `make_with_batch` on an explicit `runtime` instead of the configured
    /// one (tests and tools that compare the runtimes).
    pub fn make_with_runtime(
        profile: &CrossEncoderProfile,
        model_dir: &Path,
        batch_size: usize,
        runtime: EncoderRuntime,
    ) -> Result<Box<dyn PairScorer>, EncoderError> {
        Self::make_with_accounting(profile, model_dir, batch_size, runtime, None, PlacementUnit::NeuralEngine)
    }

    /// Build the scorer on the requested compute `unit` while registering
    /// its loaded model with a process-owned runtime allocation ledger.
    pub fn make_with_runtime_accounting(
        profile: &CrossEncoderProfile,
        model_dir: &Path,
        accounting: &crate::runtime_accounting::RuntimeModelAccountingContext,
        unit: PlacementUnit,
    ) -> Result<Box<dyn PairScorer>, EncoderError> {
        Self::make_with_accounting(
            profile,
            model_dir,
            DEFAULT_PAIR_BATCH_SIZE,
            configured_encoder_runtime()?,
            Some(accounting),
            unit,
        )
    }

    /// Accounted variant of `make_with_batch`, retaining explicit batching.
    pub fn make_with_batch_and_runtime_accounting(
        profile: &CrossEncoderProfile,
        model_dir: &Path,
        batch_size: usize,
        accounting: &crate::runtime_accounting::RuntimeModelAccountingContext,
        unit: PlacementUnit,
    ) -> Result<Box<dyn PairScorer>, EncoderError> {
        Self::make_with_accounting(profile, model_dir, batch_size, configured_encoder_runtime()?, Some(accounting), unit)
    }
}
