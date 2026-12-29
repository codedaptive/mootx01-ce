use std::collections::HashMap;

/// Resolve room from palace metadata. An explicit `room` wins; otherwise the
/// non-empty `wing`/`hall`/`room` components form the room path, with a leading
/// wing component dropped when it matches `wing_key`. Defaults to `imported`.
pub(super) fn resolve_room(metadata: &HashMap<String, String>, wing_key: Option<&str>) -> String {
    if let Some(explicit) = metadata.get("room").filter(|s| !s.is_empty()) {
        return explicit.clone();
    }
    let components: Vec<&str> = ["wing", "hall", "room"]
        .iter()
        .filter_map(|&k| metadata.get(k).filter(|s| !s.is_empty()).map(|s| s.as_str()))
        .collect();
    let wk = wing_key.unwrap_or("");
    let content: Vec<&str> = if !wk.is_empty() && components.first() == Some(&wk) && components.len() > 1 {
        components[1..].to_vec()
    } else {
        components.clone()
    };
    if content.len() > 1 {
        content.join("/")
    } else {
        content.into_iter().next().unwrap_or("imported").to_owned()
    }
}
