// stemmer/step3.rs — step3, other derivational suffixes.

use super::{replace_suffix, suffix_in_region};

/// Step 3: other derivational suffixes.
fn step3_rules() -> &'static [(&'static str, &'static str)] {
    &[
        ("ational", "ate"), ("tional", "tion"), ("alize", "al"),
        ("icate", "ic"), ("iciti", "ic"), ("ical", "ic"),
        ("ful", ""), ("ness", ""),
    ]
}

pub(super) fn step3(chars: Vec<char>, r1: usize, r2: usize) -> Vec<char> {
    for &(suffix, replacement) in step3_rules() {
        if suffix_in_region(&chars, suffix, r1) {
            return replace_suffix(chars, suffix, replacement);
        }
    }
    if suffix_in_region(&chars, "ative", r2) {
        let mut w = chars;
        w.truncate(w.len() - 5);
        return w;
    }
    chars
}
