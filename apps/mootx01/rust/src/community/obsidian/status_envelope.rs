//! `status_envelope`: an Obsidian status as the status tool answers it.

use serde_json::Value;

use crate::community::contract::mcp_envelope;
use crate::obsidian::{to_canonical_json, ObsidianStatus};

/// The MCP envelope around the status's canonical JSON object (Swift
/// `ObsidianStatus.toJSONValue`).
pub(super) fn status_envelope(status: &ObsidianStatus) -> Value {
    mcp_envelope(to_canonical_json(status).as_object().cloned().unwrap_or_default())
}

#[cfg(test)] #[path = "status_envelope_tests.rs"] mod tests;
