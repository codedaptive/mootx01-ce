use serde_json::Value;

/// The reply projection of one v2 write operation: the `structuredContent.data`
/// object and the `content[0].text` of its success reply, before the envelope
/// wraps them.
#[derive(Debug, Clone, PartialEq)]
pub struct V2WriteConfirmation {
    /// The `structuredContent.data` object.
    pub data: Value,
    /// The `content[0].text` line(s).
    pub text: String,
}
