// stemmer/step5.rs — step5, final cleanup.

use super::ends_with_short_syllable::ends_with_short_syllable;

/// Step 5: final cleanup.
pub(super) fn step5(mut chars: Vec<char>, r1: usize, r2: usize) -> Vec<char> {
    if chars.last() == Some(&'e') {
        if chars.len() - 1 >= r2 {
            chars.pop();
        } else if chars.len() - 1 >= r1 && !ends_with_short_syllable(&chars[..chars.len() - 1]) {
            chars.pop();
        }
    } else if chars.last() == Some(&'l') && chars.len() >= r2 + 1 {
        if chars.len() >= 2 && chars[chars.len() - 2] == 'l' {
            chars.pop();
        }
    }
    chars
}
