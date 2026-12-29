use super::{PalaceFetchedDrawer, PalaceResponseError};

/// Parse the id + full content from a `get_drawer` response's text blocks.
/// Used to verify a write round-tripped and to reconstruct a `NoteIR` from a
/// re-import.
pub fn parse_get_drawer(text_blocks: &[String]) -> Result<PalaceFetchedDrawer, PalaceResponseError> {
    for block in text_blocks {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(block) {
            let id = value.get("drawer_id").and_then(|v| v.as_str());
            // `content` may be empty-string; require the key present, not the
            // value non-empty, so an intentionally empty drawer still parses.
            let content = value.get("content").and_then(|v| v.as_str());
            if let (Some(id), Some(content)) = (id, content) {
                if !id.is_empty() {
                    return Ok(PalaceFetchedDrawer {
                        drawer_id: id.to_owned(),
                        content: content.to_owned(),
                    });
                }
            }
        }
    }
    Err(PalaceResponseError::MissingField(
        "drawer_id+content".to_owned(),
    ))
}
