// stemmer/step0.rs — step0, possessive endings.

use super::ends_with;

// ---------------------------------------------------------------------------
// Steps
// ---------------------------------------------------------------------------

/// Step 0: drop possessive endings.
pub(super) fn step0(chars: Vec<char>) -> Vec<char> {
    for suffix in &["'s'", "'s", "'"] {
        if ends_with(&chars, suffix) {
            let count = suffix.chars().count();
            let mut w = chars;
            w.truncate(w.len() - count);
            return w;
        }
    }
    chars
}
