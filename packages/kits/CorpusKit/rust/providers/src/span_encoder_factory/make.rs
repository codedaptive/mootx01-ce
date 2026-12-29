//! `SpanEncoderFactory`'s public entry points: the default, batched, explicit
//! runtime and accounted builds.

use std::path::Path;

use corpus_kit::encoder::{
    configured_encode_threads, configured_encoder_runtime, EncoderError, EncoderModelSpec,
    EncoderRuntime, PlacementUnit, SpanEncoder, DEFAULT_ENCODER_BATCH_SIZE,
};

use super::SpanEncoderFactory;

impl SpanEncoderFactory {
    /// Build the encoder for `spec` from `model_dir` with the default batch.
    ///
    /// Order of checks, each with its own failure class so the one stderr
    /// line the coordinator emits names the real cause:
    /// 1. directory and `vocab.txt` present → else `ModelUnavailable`;
    /// 2. `sha256(vocab.txt) == spec.tokenizer_hash` → else `TokenizerMismatch`;
    /// 3. the configured runtime (`configured_encoder_runtime`) accepts the
    ///    spec and its asset → else `LoadFailed`; a runtime this build does
    ///    not carry, or whose library or asset is missing → `ModelUnavailable`.
    pub fn make(
        spec: &EncoderModelSpec,
        model_dir: &Path,
    ) -> Result<Box<dyn SpanEncoder>, EncoderError> {
        Self::make_with_batch(
            spec,
            model_dir,
            DEFAULT_ENCODER_BATCH_SIZE,
            configured_encode_threads(),
            PlacementUnit::NeuralEngine,
        )
    }

    /// `make` with an explicit `batch_size` (the manifest's `encoder_batch`)
    /// and `threads` (`MOOTX01_ENCODE_THREADS`, see
    /// `configured_encode_threads`): seam calls the encoder runs at once, on
    /// the requested compute `unit` (the estate's `encoder.compute_unit` or
    /// `encoder.bulk_compute_unit`).
    pub fn make_with_batch(
        spec: &EncoderModelSpec,
        model_dir: &Path,
        batch_size: usize,
        threads: usize,
        unit: PlacementUnit,
    ) -> Result<Box<dyn SpanEncoder>, EncoderError> {
        Self::make_with_accounting(spec, model_dir, batch_size, threads, configured_encoder_runtime()?, None, unit)
    }

    /// `make_with_batch` on an explicit `runtime` instead of the configured
    /// one (tests and tools that compare the runtimes).
    pub fn make_with_runtime(
        spec: &EncoderModelSpec,
        model_dir: &Path,
        batch_size: usize,
        threads: usize,
        runtime: EncoderRuntime,
    ) -> Result<Box<dyn SpanEncoder>, EncoderError> {
        Self::make_with_accounting(spec, model_dir, batch_size, threads, runtime, None, PlacementUnit::NeuralEngine)
    }

    /// `make_with_batch` on the requested compute `unit` while registering
    /// the loaded model with a process-owned runtime allocation ledger.
    pub fn make_with_runtime_accounting(
        spec: &EncoderModelSpec,
        model_dir: &Path,
        accounting: &crate::runtime_accounting::RuntimeModelAccountingContext,
        unit: PlacementUnit,
    ) -> Result<Box<dyn SpanEncoder>, EncoderError> {
        Self::make_with_accounting(
            spec,
            model_dir,
            DEFAULT_ENCODER_BATCH_SIZE,
            configured_encode_threads(),
            configured_encoder_runtime()?,
            Some(accounting),
            unit,
        )
    }

    /// Accounted variant of `make_with_batch` preserving explicit batching
    /// and thread policy at the GLK activation boundary.
    pub fn make_with_batch_and_runtime_accounting(
        spec: &EncoderModelSpec,
        model_dir: &Path,
        batch_size: usize,
        threads: usize,
        accounting: &crate::runtime_accounting::RuntimeModelAccountingContext,
        unit: PlacementUnit,
    ) -> Result<Box<dyn SpanEncoder>, EncoderError> {
        Self::make_with_accounting(spec, model_dir, batch_size, threads, configured_encoder_runtime()?, Some(accounting), unit)
    }
}
