//! `DistillationInput::new`.

use super::distillation_input::DistillationInput;

impl DistillationInput {
    /// Construct a new DistillationInput from source and trailer text.
    pub fn new(original: impl Into<String>, enrichment_trailer: impl Into<String>) -> Self {
        Self {
            original: original.into(),
            enrichment_trailer: enrichment_trailer.into(),
        }
    }
}
