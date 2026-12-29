use super::Node;

impl Node {
    /// Whether this node is active (not tombstoned).
    pub fn is_active(&self) -> bool {
        self.lifecycle == 0
    }

    /// Whether this node has been tombstoned.
    pub fn is_tombstoned(&self) -> bool {
        self.lifecycle == 1
    }

    /// Derive a lookup name from a display name: Unicode NFC, trim,
    /// collapse internal whitespace to single spaces, then lowercase
    /// (Unicode lowercase mapping, not full case folding).
    /// Conformance-gated: Swift and Rust must produce byte-identical results.
    pub fn normalize_lookup_name(display_name: &str) -> String {
        use unicode_normalization::UnicodeNormalization;
        let nfc: String = display_name.nfc().collect();
        let trimmed = nfc.trim();
        // Collapse internal whitespace to single spaces
        let mut collapsed = String::with_capacity(trimmed.len());
        let mut prev_was_space = false;
        for ch in trimmed.chars() {
            if ch.is_whitespace() {
                if !prev_was_space {
                    collapsed.push(' ');
                    prev_was_space = true;
                }
            } else {
                collapsed.push(ch);
                prev_was_space = false;
            }
        }
        // `str::to_lowercase` is the Unicode lowercase mapping, not full case folding.
        // Swift's `lowercased()` matches it for ASCII.
        collapsed.to_lowercase()
    }
}
