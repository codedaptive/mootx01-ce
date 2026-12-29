// stemmer.rs — Snowball English stemmer (Porter2)
//
// Hand-ported from the canonical Snowball-language source at
// https://snowballstem.org/algorithms/english/stemmer.html.
//
// This is a direct translation and does NOT use the `rust-stemmers` crate or
// any other off-the-shelf stemmer. The conformance contract requires
// bit-identical stems across ports, and any crate that diverges on even one
// corpus vector would break it. Both ports follow the same canonical source, so
// they agree by construction. Verification is the SnowballEnglish.json
// reference corpus.
//
// ALGORITHM OVERVIEW
//   Pre-processing: leading apostrophe drop; consonant-Y marking (→ 'Y')
//   R1/R2 region computation with "gener"/"commun"/"arsen" special cases
//   Step 0:  possessive endings ('s', 's', ')
//   Step 1a: plurals and possessives
//   Step 1b: past-tense and gerund endings
//   Step 1c: terminal Y → i
//   Step 2:  common derivational suffixes
//   Step 3:  other derivational suffixes
//   Step 4:  residual long suffixes (R2)
//   Step 5:  final cleanup (terminal e, doubled l)
//   Post-processing: restore 'Y' marker → 'y'
//   Exception 0 (before all steps): irregular forms
//   Exception 2 (after step 1a): invariant-after-step-1a words


mod compute_r1;
mod ends_with_short_syllable;
mod stem;
mod step0;
mod step1a;
mod step1b;
mod step1c;
mod step2;
mod step3;
mod step4;
mod step5;

pub use stem::stem;

// ---------------------------------------------------------------------------
// Vowel helpers
// ---------------------------------------------------------------------------

/// Snowball treats 'y' as a vowel when preceded by a consonant.
/// The preprocess pass marks such Ys with uppercase 'Y' so the algorithm
/// treats them uniformly as vowels in region computation.
fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'Y')
}

fn region_start(chars: &[char], from: usize) -> usize {
    if from >= chars.len() {
        return chars.len();
    }
    let mut i = from;
    while i < chars.len() && !is_vowel(chars[i]) {
        i += 1;
    }
    while i < chars.len() && is_vowel(chars[i]) {
        i += 1;
    }
    if i < chars.len() {
        i + 1
    } else {
        chars.len()
    }
}

// ---------------------------------------------------------------------------
// Suffix helpers
// ---------------------------------------------------------------------------

fn ends_with(chars: &[char], suffix: &str) -> bool {
    let s_chars: Vec<char> = suffix.chars().collect();
    if s_chars.len() > chars.len() {
        return false;
    }
    let offset = chars.len() - s_chars.len();
    for (i, &sc) in s_chars.iter().enumerate() {
        if chars[offset + i] != sc {
            return false;
        }
    }
    true
}

fn replace_suffix(mut chars: Vec<char>, suffix: &str, replacement: &str) -> Vec<char> {
    let count = suffix.chars().count();
    chars.truncate(chars.len() - count);
    chars.extend(replacement.chars());
    chars
}

fn suffix_in_region(chars: &[char], suffix: &str, region: usize) -> bool {
    if !ends_with(chars, suffix) {
        return false;
    }
    chars.len() - suffix.chars().count() >= region
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_unchanged() {
        assert_eq!(stem(""), "");
    }

    #[test]
    fn step1a_sses() {
        assert_eq!(stem("sses"), "ss");
    }

    // Swift twin: stemIsDeterministic in Tests/LatticeLibTests/TextPrimitivesTests.swift.
    #[test]
    fn stem_is_deterministic() {
        let first = stem("running");
        let second = stem("running");
        assert_eq!(first, second);
        assert_eq!(first, "run");
    }

}
