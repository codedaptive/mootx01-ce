// retraining_phase_impl.rs: `impl RetrainingPhase`: the wire spelling.

use super::*;

impl RetrainingPhase {
    pub fn as_str(&self) -> &'static str {
        match self {
            RetrainingPhase::Training => "training",
            RetrainingPhase::ReEmbedding => "re-embedding",
            RetrainingPhase::Publishing => "publishing",
        }
    }
}
