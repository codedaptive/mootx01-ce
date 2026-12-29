use super::is_hidden_or_traversal;

/// Extract `(project_slug, filename)` from a harness memory absolute path.
///
/// Returns `None` when the path does not match, or when security checks fail
/// (path traversal, hidden files, no filename).
pub fn parse_harness_path(path: &str) -> Option<(String, String)> {
    let normalized = path.replace('\\', "/");
    let after = normalized.split("/.claude/projects/").nth(1)?;
    let mut parts = after.splitn(3, '/');
    let slug = parts.next().filter(|s| !s.is_empty())?;
    if is_hidden_or_traversal(slug) || slug.contains('/') {
        return None;
    }
    let dir = parts.next()?;
    if dir != "memory" {
        return None;
    }
    let filename = parts.next().filter(|f| !f.is_empty())?;
    if is_hidden_or_traversal(filename) {
        return None;
    }
    Some((slug.to_string(), filename.to_string()))
}
