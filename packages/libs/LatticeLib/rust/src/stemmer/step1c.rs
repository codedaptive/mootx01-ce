// stemmer/step1c.rs — step1c, terminal Y to i.

use super::is_vowel;

/// Step 1c: terminal Y → i if preceded by a consonant, word >= 3 chars.
pub(super) fn step1c(mut chars: Vec<char>) -> Vec<char> {
    if chars.len() < 3 {
        return chars;
    }
    let last = *chars.last().unwrap();
    if last == 'y' || last == 'Y' {
        let prev = chars[chars.len() - 2];
        if !is_vowel(prev) {
            let len = chars.len();
            chars[len - 1] = 'i';
        }
    }
    chars
}
