//! `SpanEncoderFactory::make_with_accounting` (the directory and vocabulary
//! checks every build runs) and `SpanEncoderFactory::hex_digest`.

use std::path::Path;

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, EncoderRuntime, PlacementUnit, SpanEncoder};
use substrate_kernel::sha256;

use super::SpanEncoderFactory;

impl SpanEncoderFactory {
    pub(super) fn make_with_accounting(
        spec: &EncoderModelSpec,
        model_dir: &Path,
        batch_size: usize,
        threads: usize,
        runtime: EncoderRuntime,
        accounting: Option<&crate::runtime_accounting::RuntimeModelAccountingContext>,
        unit: PlacementUnit,
    ) -> Result<Box<dyn SpanEncoder>, EncoderError> {
        if !model_dir.is_dir() {
            return Err(EncoderError::ModelUnavailable(format!(
                "{}: no such directory",
                model_dir.display()
            )));
        }
        super::verify_vocabulary(model_dir, &spec.tokenizer_hash)?;
// Charged before the model loads: a program the admission ledger refuses
// is never loaded. The lease releases itself if the load below fails.
        let allocation = accounting.map(|context| context.reserve(&spec.model_id, model_dir)).transpose()?;
        Self::load_runtime(spec, model_dir, batch_size, threads, runtime, allocation, unit)
    }

/// Lowercase SHA-256 hex of `bytes`, through the substrate's conformance-gated SHA-256.
    pub fn hex_digest(bytes: &[u8]) -> String {
        sha256::hash(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }
}
