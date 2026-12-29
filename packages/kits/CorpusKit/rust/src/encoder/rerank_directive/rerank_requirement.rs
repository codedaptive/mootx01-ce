// rerank_requirement.rs: `RerankRequirement`, the execution contract of an apply request.

use serde::{Deserialize, Serialize};

/// Execution contract for an apply request.  The default preserves the
/// best-effort stage used by ordinary recall; transcript recall asks for the
/// fail-closed source/span contract explicitly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RerankRequirement {
    #[default]
    BestEffort,
    StrictTranscript,
}
