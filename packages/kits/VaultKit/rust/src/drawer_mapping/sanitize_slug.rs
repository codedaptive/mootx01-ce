use super::DrawerMapping;

impl DrawerMapping {
    /// Sanitize a string into a slug: lowercase, collapse sequences of
    /// non-alphanumeric characters to a single `-`, trim leading/trailing
    /// `-`, truncate to 60 characters.
    pub fn sanitize_slug(input: &str) -> String {
        let lowered = input.to_lowercase();
        // Replace any run of non-alphanumeric chars with a single `-`.
        let mut result = String::with_capacity(lowered.len());
        let mut last_was_sep = true; // start true to trim leading `-`
        for ch in lowered.chars() {
            if ch.is_alphanumeric() {
                result.push(ch);
                last_was_sep = false;
            } else if !last_was_sep {
                result.push('-');
                last_was_sep = true;
            }
        }
        // Trim trailing `-`
        let trimmed = result.trim_end_matches('-');
        // Truncate to 60 characters with trailing-hyphen trim.
        // Hard cut (no word-boundary seek), then strip trailing hyphens.
        if trimmed.len() <= 60 {
            trimmed.to_owned()
        } else {
            trimmed[..60].trim_end_matches('-').to_owned()
        }
    }
}
