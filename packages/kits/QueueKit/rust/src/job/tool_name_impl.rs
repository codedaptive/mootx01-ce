// impl ToolName: construction, raw value and allowlist check.

use super::ToolName;

impl ToolName {
    /// Construct from a raw string.
    pub fn new(raw: impl Into<String>) -> Self {
        ToolName(raw.into())
    }

    /// The raw string value.
    pub fn raw_value(&self) -> &str {
        &self.0
    }

    /// Validate that this ToolName appears in `allowlist`.
    /// Returns `Err(QueueError::UnknownTool)` if not found.
    pub fn validate(
        &self,
        allowlist: &[ToolName],
    ) -> Result<(), crate::error::QueueError> {
        if allowlist.contains(self) {
            Ok(())
        } else {
            Err(crate::error::QueueError::UnknownTool(self.0.clone()))
        }
    }
}
