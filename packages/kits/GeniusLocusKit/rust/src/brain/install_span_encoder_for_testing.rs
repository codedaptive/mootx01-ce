//! Test seam: give an estate a span encoder with no model on disk. Compiled
//! only under `cfg(test)` or the `test-seams` feature.

use std::sync::Arc;

use corpus_kit::encoder::SpanEncoder;

use crate::{EstateCoordinator, EstateHandle};

impl EstateCoordinator {
    /// The test-only install; the shipped build never calls it. Registers
    /// `encoder` for `handle` watched for the estate's span-encoder lane, as
    /// activation registers a loaded model, so a lane-fatal error from its
    /// encodings turns the lane off. Does nothing while the lane is dead for
    /// this open (`register_span_encoder`).
    pub fn install_span_encoder_for_testing(&mut self, handle: &EstateHandle, encoder: Arc<dyn SpanEncoder>) {
        self.register_span_encoder(handle, self.watched_span_encoder(handle, encoder));
    }
}
