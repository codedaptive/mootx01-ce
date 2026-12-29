//! `EstateCoordinator::span_rerank_source`: the span rerank stage recall
//! runs for one estate.

use std::sync::Arc;

use super::{EstateCoordinator, EstateHandle};
use crate::span_rerank::SpanRerankSource;

impl EstateCoordinator {
    /// The span rerank source registered for `handle` (`register_span_rerank`),
    /// or `None` when none is registered or the span-encoder lane is dead for
    /// this open (`span_encoder_lane_dead_cause`): recall then runs
    /// lexical-only. Every recall read of the stage goes through here.
    pub(crate) fn span_rerank_source(&self, handle: &EstateHandle) -> Option<Arc<SpanRerankSource>> {
        if self.span_encoder_lane_dead_cause(handle).is_some() {
            return None;
        }
        self.span_rerank_sources.get(handle).cloned()
    }
}
