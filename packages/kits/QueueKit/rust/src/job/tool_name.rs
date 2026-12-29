// ToolName: a tool name checked against a caller's allowlist (QUEUEKIT_INTERFACE § 2).

use serde::{Deserialize, Serialize};

/// Tool name used in allowlist validation (QUEUEKIT_INTERFACE § 2).
///
/// The allowlist is caller-defined; QueueKit validates that any ToolName
/// submitted in a job's extensions is in the registered set when the
/// backend chooses to enforce it. `ToolName::validate` performs the check.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ToolName(pub String);
