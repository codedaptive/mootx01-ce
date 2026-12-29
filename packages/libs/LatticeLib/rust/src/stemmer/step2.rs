// stemmer/step2.rs — step2, common derivational suffixes.

use super::{replace_suffix, suffix_in_region};

/// Step 2: common derivational suffixes.
fn step2_rules() -> &'static [(&'static str, &'static str)] {
    &[
        ("ational", "ate"), ("tional", "tion"), ("enci", "ence"),
        ("anci", "ance"), ("abli", "able"), ("entli", "ent"),
        ("izer", "ize"), ("ization", "ize"), ("ation", "ate"),
        ("ator", "ate"), ("alism", "al"), ("aliti", "al"),
        ("alli", "al"), ("fulness", "ful"), ("ousli", "ous"),
        ("ousness", "ous"), ("iveness", "ive"), ("iviti", "ive"),
        ("biliti", "ble"), ("bli", "ble"), ("ogi", "og"),
        ("fulli", "ful"), ("lessli", "less"),
    ]
}

pub(super) fn step2(chars: Vec<char>, r1: usize) -> Vec<char> {
    // Special: "logi" rule requires preceding "l".
    if suffix_in_region(&chars, "logi", r1) {
        if chars.len() >= 5 && chars[chars.len() - 5] == 'l' {
            return replace_suffix(chars, "logi", "log");
        }
    }
    // Special: "li" rule requires preceding valid li-ending.
    if suffix_in_region(&chars, "li", r1) {
        if chars.len() >= 3 {
            let prev = chars[chars.len() - 3];
            if "cdeghkmnrt".contains(prev) {
                let mut w = chars;
                w.truncate(w.len() - 2);
                return w;
            }
        }
    }
    for &(suffix, replacement) in step2_rules() {
        if suffix_in_region(&chars, suffix, r1) {
            return replace_suffix(chars, suffix, replacement);
        }
    }
    chars
}
