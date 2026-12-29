use super::DrawerMapping;

impl DrawerMapping {
    // MARK: - Slug derivation (Decision B1)

    /// Derive a human-readable slug from a note's content for use in the
    /// vault filename. The slug is derived from the first Markdown heading
    /// (`# text`) encountered on any line, falling back to the first
    /// non-empty line. Sanitized to `[a-z0-9-]` max 60 characters.
    /// A UUID-prefix fallback is used when content is empty or all-whitespace.
    pub fn slug(content: &str, id: &str) -> String {
        let mut first_line: Option<String> = None;
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some(heading) = trimmed.strip_prefix("# ") {
                // First heading on any line wins.
                return Self::sanitize_slug(heading);
            }
            // Capture the first non-empty, non-heading line as fallback.
            if first_line.is_none() {
                first_line = Some(trimmed.to_owned());
            }
        }
        if let Some(line) = first_line {
            let s = Self::sanitize_slug(&line);
            if !s.is_empty() {
                return s;
            }
        }
        // UUID-prefix fallback for empty/whitespace-only content.
        // Truncate the id to a short prefix (8 hex chars) for readability.
        let prefix = id.replace('-', "");
        format!("note-{}", &prefix[..8.min(prefix.len())])
    }
}
