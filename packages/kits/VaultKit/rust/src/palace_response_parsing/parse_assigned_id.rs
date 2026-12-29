/// Parse the assigned id from a write response's text blocks, given the id key
/// that tool returns. The four-noun generalization of [`parse_add_drawer_id`]:
/// `add_drawer` → `drawer_id`, `create_tunnel` → `id` (bare key),
/// `kg_add` → `triple_id`, `diary_write` → `entry_id` (verified live,
/// v3.3.3). The `already_exists` shape carries the same key. Returns `None`
/// when no block carries a non-empty value for `id_key`.
///
/// [`parse_add_drawer_id`]: crate::palace_response_parsing::parse_add_drawer_id()
pub fn parse_assigned_id(text_blocks: &[String], id_key: &str) -> Option<String> {
    for block in text_blocks {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(block) {
            if let Some(id) = value.get(id_key).and_then(|v| v.as_str()) {
                if !id.is_empty() {
                    return Some(id.to_owned());
                }
            }
        }
    }
    None
}
