// stemmer/step1a.rs — step1a, plural and possessive endings.

use super::{ends_with, is_vowel, replace_suffix};

/// Step 1a: handle plural and possessive endings.
pub(super) fn step1a(chars: Vec<char>) -> Vec<char> {
    if ends_with(&chars, "sses") {
        return replace_suffix(chars, "sses", "ss");
    }
    if ends_with(&chars, "ied") || ends_with(&chars, "ies") {
        let suffix = if ends_with(&chars, "ied") { "ied" } else { "ies" };
        // "ied" / "ies" of length > 4 becomes -i, else -ie.
        if chars.len() > suffix.len() + 1 {
            return replace_suffix(chars, suffix, "i");
        }
        return replace_suffix(chars, suffix, "ie");
    }
    if ends_with(&chars, "ss") || ends_with(&chars, "us") {
        return chars;
    }
    if ends_with(&chars, "s") {
        // Drop s only if the word contains a vowel before the last letter.
        if chars.len() >= 3 {
            let prefix = &chars[..chars.len() - 2];
            if prefix.iter().any(|&c| is_vowel(c)) {
                let mut w = chars;
                w.pop();
                return w;
            }
        }
    }
    chars
}
