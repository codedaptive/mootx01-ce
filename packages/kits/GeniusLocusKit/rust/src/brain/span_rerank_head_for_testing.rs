//! Test seam: read the head size of an estate's registered span rerank
//! stage. Compiled only under `cfg(test)` or the `test-seams` feature.

use crate::{EstateCoordinator, EstateHandle};

impl EstateCoordinator {
    /// The test-only read; the shipped build never calls it. The head size of
    /// the span rerank source registered for `handle` (`register_span_rerank`),
    /// or `None` when none is registered or the span-encoder lane is dead for
    /// this open (`span_rerank_source`). No public surface reports the head a
    /// source was registered with, so a test of what activation registers
    /// reads it here.
    pub fn span_rerank_head_for_testing(&self, handle: &EstateHandle) -> Option<usize> {
        self.span_rerank_source(handle).map(|source| source.head)
    }
}
