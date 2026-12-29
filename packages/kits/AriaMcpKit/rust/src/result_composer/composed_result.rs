//! `ComposedResult`, the composer's text plus structuredContent output.

use serde_json::Value;

/// The full dual-format output from the composer: text payload and
/// structuredContent JSON. The text is the AI surface and audit fallback;
/// the structured block is the machine-consumption target.
pub struct ComposedResult {
    /// Text payload (the MCP `content[0].text` value).
    pub text: String,
    /// structuredContent JSON value, or None for surfaces that do not
    /// declare a structuredContent schema (S3/S4/S5/S6 text-only surfaces).
    pub structured: Option<Value>,
}
