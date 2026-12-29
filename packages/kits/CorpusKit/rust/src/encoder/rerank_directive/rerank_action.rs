// rerank_action.rs: `RerankAction`, bypass or apply.

use serde::{Deserialize, Serialize};

/// The requested action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RerankAction {
    /// Leave the recall order as fused; the stage does not run.
    Bypass,
    /// Run the pair scorer over the head of the final pool and fuse.
    Apply,
}
