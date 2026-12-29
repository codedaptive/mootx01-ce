// stemmer/stem.rs — stem, the Snowball Porter2 stem of one English word.

use super::compute_r1::compute_r1;
use super::step0::step0;
use super::step1a::step1a;
use super::step1b::step1b;
use super::step1c::step1c;
use super::step2::step2;
use super::step3::step3;
use super::step4::step4;
use super::step5::step5;
use super::{is_vowel, region_start};
use std::collections::HashMap;

/// Stem an English word using the Snowball Porter2 algorithm.
/// Returns the stem (lowercased). Deterministic: no random or time-dependent
/// components.
pub fn stem(token: &str) -> String {
    if token.is_empty() {
        return token.to_owned();
    }

    // Snowball spec: words shorter than 3 letters are not stemmed.
    if token.chars().count() < 3 {
        return token.to_owned();
    }

    let lowered: String = token.to_lowercase();
    let mut w: Vec<char> = lowered.chars().collect();

    // Exception 0: irregular forms handled before any suffix removal.
    let s: String = w.iter().collect();
    if let Some(exc) = irregular_exceptions().get(s.as_str()) {
        return exc.to_string();
    }

    // Pre-processing: leading apostrophe and consonant-Y marking.
    w = preprocess(w);

    let r1 = compute_r1(&w);
    let r2 = compute_r2(&w, r1);

    w = step0(w);
    w = step1a(w);

    // Exception 2: invariant after step 1a.
    let s: String = w.iter().collect();
    if invariant_after_step1a().contains(&s.as_str()) {
        return s;
    }

    w = step1b(w, r1);
    w = step1c(w);
    w = step2(w, r1);
    w = step3(w, r1, r2);
    w = step4(w, r2);
    w = step5(w, r1, r2);

    // Restore 'Y' marker → 'y'.
    let result: String = w.iter().collect();
    result.replace('Y', "y")
}

/// Pre-process: drop leading apostrophe; mark consonant-Y patterns with 'Y'.
fn preprocess(mut chars: Vec<char>) -> Vec<char> {
    if chars.first() == Some(&'\'') {
        chars.remove(0);
    }
    if chars.first() == Some(&'y') {
        chars[0] = 'Y';
    }
    let len = chars.len();
    for i in 1..len {
        if chars[i] == 'y' && !is_vowel(chars[i - 1]) {
            chars[i] = 'Y';
        }
    }
    chars
}

/// R2 is the region after the first non-vowel following a vowel within R1.
fn compute_r2(chars: &[char], r1: usize) -> usize {
    region_start(chars, r1)
}

// ---------------------------------------------------------------------------
// Exception lists
// ---------------------------------------------------------------------------

fn irregular_exceptions() -> HashMap<&'static str, &'static str> {
    let mut m = HashMap::new();
    m.insert("skis", "ski");
    m.insert("skies", "sky");
    m.insert("dying", "die");
    m.insert("lying", "lie");
    m.insert("tying", "tie");
    m.insert("idly", "idl");
    m.insert("gently", "gentl");
    m.insert("ugly", "ugli");
    m.insert("early", "earli");
    m.insert("only", "onli");
    m.insert("singly", "singl");
    m.insert("sky", "sky");
    m.insert("news", "news");
    m.insert("howe", "howe");
    m.insert("atlas", "atlas");
    m.insert("cosmos", "cosmos");
    m.insert("bias", "bias");
    m.insert("andes", "andes");
    m
}

fn invariant_after_step1a() -> &'static [&'static str] {
    &[
        "inning", "outing", "canning", "herring",
        "earring", "proceed", "exceed", "succeed",
    ]
}
