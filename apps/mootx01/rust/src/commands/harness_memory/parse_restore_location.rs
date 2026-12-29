use super::is_hidden_or_traversal;

pub(super) fn parse_restore_location(location: &str) -> Option<(String, String)> {
    let after = location
        .strip_prefix("harness-import/")
        .or_else(|| location.strip_prefix("harness/"))
        .unwrap_or(location);
    let (slug, filename) = after.split_once('/')?;
    if is_unsafe_segment(slug) || is_unsafe_segment(filename) {
        return None;
    }
    Some((slug.to_string(), filename.to_string()))
}

fn is_unsafe_segment(segment: &str) -> bool {
    segment.is_empty() || is_hidden_or_traversal(segment) || segment.contains(['/', '\\', ':'])
}
