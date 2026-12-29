use std::collections::HashMap;

/// The room display name for one parent node id: `""` when the id is `None`,
/// empty or absent from `names`.
pub(super) fn room(parent_node_id: Option<&str>, names: &HashMap<String, (String, String)>) -> String {
    parent_node_id
        .filter(|id| !id.is_empty())
        .and_then(|id| names.get(id))
        .map(|(_, room)| room.clone())
        .unwrap_or_default()
}
