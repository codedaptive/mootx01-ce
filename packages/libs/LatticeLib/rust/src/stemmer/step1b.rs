// stemmer/step1b.rs — step1b, past-tense and gerund endings.

use super::compute_r1::compute_r1;
use super::ends_with_short_syllable::ends_with_short_syllable;
use super::{ends_with, is_vowel, replace_suffix};

/// Step 1b: handle past tense and gerund endings.
pub(super) fn step1b(chars: Vec<char>, r1: usize) -> Vec<char> {
    // eedly / eed preempts ed/ing: even if NOT in R1, word is left unchanged.
    if ends_with(&chars, "eedly") {
        if chars.len() - 5 >= r1 {
            return replace_suffix(chars, "eedly", "ee");
        }
        return chars;
    }
    if ends_with(&chars, "eed") {
        if chars.len() - 3 >= r1 {
            return replace_suffix(chars, "eed", "ee");
        }
        return chars;
    }

    for suffix in &["ingly", "edly", "ing", "ed"] {
        if ends_with(&chars, suffix) {
            let stem_len = chars.len() - suffix.len();
            let stem: Vec<char> = chars[..stem_len].to_vec();
            if stem.iter().any(|&c| is_vowel(c)) {
                let mut w = stem;
                if w.len() >= 2 {
                    let last2: String = w.iter().rev().take(2).collect::<String>().chars().rev().collect();
                    if last2 == "at" || last2 == "bl" || last2 == "iz" {
                        w.push('e');
                        return w;
                    }
                    if is_double_consonant(&w) {
                        w.pop();
                        return w;
                    }
                }
                if is_short_word(&w) {
                    w.push('e');
                }
                return w;
            }
            return chars;
        }
    }
    chars
}

fn is_short_word(chars: &[char]) -> bool {
    // Short word: R1 is at or after the end AND ends in a short syllable.
    let r1 = compute_r1(chars);
    if r1 < chars.len() {
        return false;
    }
    ends_with_short_syllable(chars)
}

fn is_double_consonant(chars: &[char]) -> bool {
    if chars.len() < 2 {
        return false;
    }
    let n = chars.len();
    let last = chars[n - 1];
    let prev = chars[n - 2];
    if last != prev {
        return false;
    }
    "bdfgmnprt".contains(last)
}
