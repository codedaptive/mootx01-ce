//! shingle_similarity.rs — character-shingle Jaccard similarity.
//!
//! The substrate-owned set-similarity primitive used by recall-ranking
//! diversity passes (MMR).
//!
//!   sim(a, b) = |S(a) ∩ S(b)| / |S(a) ∪ S(b)|
//!
//! where S(x) is the set of 3-Unicode-scalar lowercase shingles of x.
//!
//! WHY THIS LIVES IN THE SUBSTRATE (I-25). NeuronKit's `hybrid_recall`
//! MMR rerank and GeniusLocusKit's recall `union_best_mmr_shingles` both
//! shingle through this module, so the math has one owner here. GLK
//! cannot depend on NeuronKit (layering). Both kits depend on SubstrateML,
//! which sits below both.
//!
//! DETERMINISM. A pure function of the two input strings — no locale
//! transforms, no stemming, no tokeniser, no randomness, no clock. Case
//! folding via `to_lowercase()` covers the ASCII content the recall path
//! shingles. The result is an f32 ratio of
//! integer cardinalities, bit-identical across implementations
//! and conformance-gated.
//!
//! EDGE-CASE CONTRACT:
//!   - A string shorter than the window (1–2 Unicode scalars) yields a single
//!     shingle: the whole lowercased string. The empty string yields the
//!     empty set.
//!   - Both sets empty -> 0.0 (no overlap).
//!   - Union non-empty -> |∩| / |∪| in f32.

mod shingles;
mod similarity;
mod similarity_sets;
mod window_size;

pub use shingles::shingles;
pub use similarity::similarity;
pub use similarity_sets::similarity_sets;
pub use window_size::WINDOW_SIZE;

#[cfg(test)]
use std::collections::BTreeSet;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_has_no_shingles() {
        assert!(shingles("").is_empty());
    }

    #[test]
    fn windows_over_unicode_scalars_pin_the_cross_port_shape() {
        // "a" + U+0301 (combining acute) + "bc": four chars (scalars). The
        // windows run over unicode scalars.
        let mut expect = BTreeSet::new();
        expect.insert("a\u{0301}b".to_string());
        expect.insert("\u{0301}bc".to_string());
        assert_eq!(shingles("a\u{0301}bc"), expect);
        let mut two = BTreeSet::new();
        two.insert("e\u{0301}".to_string());
        assert_eq!(shingles("e\u{0301}"), two);
    }

    #[test]
    fn short_input_returns_whole_lowercased_string() {
        let mut expect = BTreeSet::new();
        expect.insert("ab".to_string());
        assert_eq!(shingles("ab"), expect);
        assert_eq!(shingles("AB"), expect);
    }

    #[test]
    fn windows_are_three_char_lowercased() {
        let mut expect = BTreeSet::new();
        for w in ["cat", "atd", "tdo", "dog"] {
            expect.insert(w.to_string());
        }
        assert_eq!(shingles("catdog"), expect);
        assert_eq!(shingles("CatDog"), expect);
    }

    #[test]
    fn identical_strings_score_one() {
        assert_eq!(similarity("organic chemistry", "organic chemistry"), 1.0);
    }

    #[test]
    fn disjoint_strings_score_zero() {
        assert_eq!(similarity("abcdef", "ghijkl"), 0.0);
    }

    #[test]
    fn both_empty_score_zero() {
        assert_eq!(similarity("", ""), 0.0);
    }

    #[test]
    fn one_empty_scores_zero() {
        // S("") is empty, so intersection is 0 and union is |S(other)|.
        assert_eq!(similarity("", "catdog"), 0.0);
    }

    #[test]
    fn symmetric() {
        let ab = similarity("organic chemistry", "organic physics");
        let ba = similarity("organic physics", "organic chemistry");
        assert_eq!(ab, ba);
    }

    #[test]
    fn in_unit_range() {
        for (a, b) in [("hello world", "hello there"), ("abc", "xyz"),
                       ("aaa", "aaaa"), ("the quick brown fox", "the quick brown dog")] {
            let s = similarity(a, b);
            assert!(s >= 0.0 && s <= 1.0);
        }
    }

    #[test]
    fn partial_overlap_is_ratio() {
        // "abcd" -> {abc, bcd}; "abce" -> {abc, bce}.
        // intersection {abc} = 1; union {abc, bcd, bce} = 3.
        let s = similarity("abcd", "abce");
        assert_eq!(s, 1.0 / 3.0);
    }
}
