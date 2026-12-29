use super::PalaceResponseError;

/// Parse the `drawer_id` MemPalace assigned (or echoed) from an `add_drawer`
/// response's text blocks. Handles both the fresh-write and `already_exists`
/// shapes — both carry `drawer_id`.
pub fn parse_add_drawer_id(text_blocks: &[String]) -> Result<String, PalaceResponseError> {
    for block in text_blocks {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(block) {
            if let Some(id) = value.get("drawer_id").and_then(|v| v.as_str()) {
                if !id.is_empty() {
                    return Ok(id.to_owned());
                }
            }
        }
    }
    Err(PalaceResponseError::MissingField("drawer_id".to_owned()))
}
