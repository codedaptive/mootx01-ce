/// Hand-rolled TOML line scanner: returns the raw value for `[table] key = value`.
///
/// Preserves comments, ordering, and unrelated tables. Returns `None` when
/// the key is absent from the specified table.
pub fn toml_value<'a>(text: &'a str, table: &str, key: &str) -> Option<&'a str> {
    let mut active_table: Option<&str> = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') && !trimmed.starts_with("[[") {
            active_table = Some(&trimmed[1..trimmed.len() - 1]);
            continue;
        }
        if active_table != Some(table) {
            continue;
        }
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some(eq_pos) = trimmed.find('=') {
            let lhs = trimmed[..eq_pos].trim();
            if lhs == key {
                return Some(trimmed[eq_pos + 1..].trim());
            }
        }
    }
    None
}
