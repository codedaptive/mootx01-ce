// stemmer/step4.rs — step4, residual long suffixes in R2.

use super::ends_with;

/// Step 4: residual long suffixes (R2 region only).
fn step4_suffixes() -> &'static [&'static str] {
    &[
        "ement", "ance", "ence", "able", "ible", "ment",
        "ant", "ent", "ism", "ate", "iti", "ous", "ive",
        "ize", "al", "er", "ic",
    ]
}

pub(super) fn step4(chars: Vec<char>, r2: usize) -> Vec<char> {
    // Snowball longest-match rule: find the longest matching suffix from the
    // table; if it's in R2, strip it; if not, leave unchanged.
    // No fall-through to shorter suffixes.
    let mut longest: Option<&str> = None;
    for &suffix in step4_suffixes() {
        if ends_with(&chars, suffix) {
            if longest.is_none() || suffix.len() > longest.unwrap().len() {
                longest = Some(suffix);
            }
        }
    }
    // The "ion" rule (requires preceding s or t) is checked separately.
    if ends_with(&chars, "ion") {
        let ion_len = 3;
        if longest.is_none() || ion_len > longest.unwrap().len() {
            if chars.len() >= 4 {
                let prev = chars[chars.len() - 4];
                if prev == 's' || prev == 't' {
                    longest = Some("ion");
                }
            }
        }
    }
    let suffix = match longest {
        None => return chars,
        Some(s) => s,
    };
    let start = chars.len() - suffix.chars().count();
    if start >= r2 {
        let mut w = chars;
        w.truncate(start);
        return w;
    }
    chars
}
