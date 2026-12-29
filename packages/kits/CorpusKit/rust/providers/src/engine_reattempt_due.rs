//! When an ONNX graph set re-attempts the Neural Engine from a fallback.

use std::time::Duration;

use crate::onnx_graph_set::REATTEMPT_SECONDS;

pub(crate) fn reattempt_due(requested_engine: bool, on_engine: bool, elapsed: Option<Duration>) -> bool {
    requested_engine && !on_engine
        && !elapsed.is_some_and(|elapsed| elapsed.as_secs() < REATTEMPT_SECONDS)
}

#[cfg(test)]
#[path = "engine_reattempt_due_tests.rs"]
mod tests;
