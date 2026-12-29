use super::DatasetHandleContent;

impl DatasetHandleContent {
    /// Encode to a JSON string for storage in `Drawer.content`.
    ///
    /// Returns an error string (not a typed error) so callers can wrap it
    /// as `LocusKitError::InvalidContent` if needed.
    pub fn encode(&self) -> Result<String, String> {
        serde_json::to_string(self)
            .map_err(|e| format!("DatasetHandleContent: JSON encode failed: {}", e))
    }

    /// Decode from the JSON string stored in `Drawer.content`.
    ///
    /// Returns an error string so callers can wrap it as
    /// `LocusKitError::InvalidContent` if needed.
    pub fn decode(json: &str) -> Result<DatasetHandleContent, String> {
        serde_json::from_str(json)
            .map_err(|e| format!("DatasetHandleContent: JSON decode failed: {}", e))
    }
}
