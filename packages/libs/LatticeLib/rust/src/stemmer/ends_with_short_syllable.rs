// stemmer/ends_with_short_syllable.rs — ends_with_short_syllable, the Snowball short-syllable test.

use super::is_vowel;

// ---------------------------------------------------------------------------
// Syllable helpers
// ---------------------------------------------------------------------------

/// A short syllable per Snowball: a vowel followed by a non-vowel non-w-x-Y
/// at the end of the word, OR a vowel-non-vowel pair at the start of the word.
pub(super) fn ends_with_short_syllable(chars: &[char]) -> bool {
    if chars.len() < 2 {
        return false;
    }
    let n = chars.len();
    let last = chars[n - 1];
    let second_last = chars[n - 2];
    if n == 2 {
        // (vowel)(non-vowel) at start of word.
        return is_vowel(second_last) && !is_vowel(last);
    }
    // (non-vowel)(vowel)(non-vowel-w-x-Y).
    let third_last = chars[n - 3];
    if "wxY".contains(last) {
        return false;
    }
    !is_vowel(third_last) && is_vowel(second_last) && !is_vowel(last)
}
