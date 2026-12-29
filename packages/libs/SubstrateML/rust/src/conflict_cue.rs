//! Deterministic pairwise text-conflict screen — the substrate-owned
//! primitive behind the contradiction hunter (dreaming's content-driven
//! phase and the `moot_hunt_contradictions` sweep).
//!
//! Four cues, checked strongest-first: `ValueDivergence` (same token
//! template differing only in digit-bearing positions),
//! `NegationAsymmetry` (same claim, negation cue on exactly one side),
//! `MarkerRevision` (revision/supersession marker over substantially
//! similar content), and `WordExclusion` (shared leading anchor with
//! word-valued digit-free divergent tails on both sides — reached only
//! when the first three cues all declined, and structurally clamped
//! below `STRONG_THRESHOLD` so it never auto-proposes). Scores derive
//! from the conformance-gated `shingle_similarity` plus integer ratios,
//! so results are bit-identical across implementations; the test vectors
//! below pin the (kind, score) outputs.
//!
//! This root is over 150 lines only because of its inline tests.

mod bigram_matches;
mod conflict_cue_kind;
mod conflict_cue_kind_impl;
mod conflict_cue_result;
mod evaluate;
mod has_marker;
mod lexicons;
mod negation_count;
mod strip_negation;
mod thresholds;
mod tokenize;

pub use conflict_cue_kind::ConflictCueKind;
pub use conflict_cue_result::ConflictCueResult;
pub use evaluate::evaluate;
pub use thresholds::{BORDERLINE_THRESHOLD, STRONG_THRESHOLD};
pub(crate) use tokenize::tokenize;

#[cfg(test)]
use crate::shingle_similarity;
#[cfg(test)]
use thresholds::{WORD_EXCLUSION_BAND_WIDTH, WORD_EXCLUSION_CEILING};

#[cfg(test)]
mod tests {
    use super::*;

    // Any change to the lexicons, tokenizer, or scoring must update these vectors.

    #[test]
    fn tokenizer_contract() {
        assert_eq!(tokenize("Bob lives in Paris."), ["bob", "lives", "in", "paris"]);
        assert_eq!(tokenize("shipped in v1.0.30!"), ["shipped", "in", "v1.0.30"]);
        assert!(tokenize("...").is_empty());
        assert_eq!(tokenize("Isn't  DONE"), ["isn", "t", "done"]);

        // U+0130 İ lowercases (to_lowercase) to "i" + U+0307 (combining dot above).
        // U+0307 is not is_ascii_lowercase, so it acts as a separator.
        assert_eq!(tokenize("İ1 x2 y3 z4"), ["i", "1", "x2", "y3", "z4"]);
        assert_eq!(tokenize("i1 x2 y3 z4"), ["i1", "x2", "y3", "z4"]);
    }

    // Unicode scalar conformance test.
    #[test]
    fn unicode_combining_mark_tokenizer() {
        // İ1 splits at the combining scalar; i1 does not.
        let with_dot = tokenize("İ1 x2 y3 z4");
        let plain_i  = tokenize("i1 x2 y3 z4");
        assert_ne!(with_dot, plain_i);
        assert_eq!(with_dot, ["i", "1", "x2", "y3", "z4"]);

        // evaluate() for "İ1 x2 y3 z4" vs "i1 x2 y3 z4": different token
        // streams, no negation/marker/digit-only diffs — no cue fires.
        let r = evaluate("İ1 x2 y3 z4", "i1 x2 y3 z4");
        assert_eq!(r.kind, ConflictCueKind::None);
    }

    #[test]
    fn negation_asymmetry_fires() {
        let r = evaluate("Bob lives in Paris", "Bob does not live in Paris");
        assert_eq!(r.kind, ConflictCueKind::NegationAsymmetry);
        assert!(r.score >= BORDERLINE_THRESHOLD);

        let contraction = evaluate(
            "the feature flag is enabled in production",
            "the feature flag isn't enabled in production",
        );
        assert_eq!(contraction.kind, ConflictCueKind::NegationAsymmetry);
        assert!(contraction.score >= STRONG_THRESHOLD);

        let no_longer = evaluate(
            "the staging server is reachable from the office network",
            "the staging server is no longer reachable from the office network",
        );
        assert_eq!(no_longer.kind, ConflictCueKind::NegationAsymmetry);
        assert!(no_longer.score >= STRONG_THRESHOLD);
    }

    #[test]
    fn value_divergence_fires() {
        let r = evaluate("the API timeout is 30 seconds", "the API timeout is 90 seconds");
        assert_eq!(r.kind, ConflictCueKind::ValueDivergence);
        assert_eq!(r.score, 5.0f32 / 6.0f32);

        let version = evaluate(
            "the fix shipped in release 1.0.29",
            "the fix shipped in release 1.0.30",
        );
        assert_eq!(version.kind, ConflictCueKind::ValueDivergence);
        assert!(version.score >= STRONG_THRESHOLD);
    }

    #[test]
    fn marker_revision_fires() {
        let r = evaluate(
            "use the staging endpoint for uploads",
            "the staging endpoint for uploads is deprecated",
        );
        assert_eq!(r.kind, ConflictCueKind::MarkerRevision);
        assert!(r.score >= BORDERLINE_THRESHOLD);
    }

    #[test]
    fn precision_guards_do_not_fire() {
        assert_eq!(evaluate("Bob lives in Paris", "Bob lives in Paris").kind, ConflictCueKind::None);
        assert_eq!(
            evaluate("Bob lives in Paris", "the deploy pipeline is not green").kind,
            ConflictCueKind::None
        );
        // Both sides negated → same stance; and the tail is a pure
        // extension (no divergent value phrase on one side), so
        // WordExclusion must not claim it either.
        assert_eq!(
            evaluate("Bob does not live in Paris", "Bob does not live in Paris anymore").kind,
            ConflictCueKind::None
        );
        // Different word (non-value) in the same template must NOT fire
        // ValueDivergence — but it IS the word-valued exclusion class,
        // so cue 4 surfaces it as a borderline candidate for the agent.
        assert_eq!(
            evaluate("Bob lives in Paris today", "Bob lives in Rome today").kind,
            ConflictCueKind::WordExclusion
        );
        assert_eq!(evaluate("", "Bob lives in Paris").kind, ConflictCueKind::None);
    }

    #[test]
    fn word_exclusion_corpus_classes() {
        let pairs: &[(&str, &str)] = &[
            // employer — 6 tokens each, 4-token anchor
            ("Riley Nakamura works at Acme Robotics.",
             "Riley Nakamura works at Northwind Analytics."),
            // city — 5 tokens each, 4-token anchor
            ("Riley Nakamura lives in Lisbon.",
             "Riley Nakamura lives in Toronto."),
            // role — 6 tokens each, 3-token anchor ("a" vs "an" diverges)
            ("Riley Nakamura is a staff engineer.",
             "Riley Nakamura is an engineering manager."),
            // language — 5 tokens each, 4-token anchor
            ("Riley Nakamura primarily writes Swift.",
             "Riley Nakamura primarily writes Rust."),
        ];
        for (a, b) in pairs {
            let r = evaluate(a, b);
            assert_eq!(r.kind, ConflictCueKind::WordExclusion, "pair: {a:?} vs {b:?}");
            assert!(r.score >= BORDERLINE_THRESHOLD);
            assert!(r.score <= WORD_EXCLUSION_CEILING);
            assert!(r.score < STRONG_THRESHOLD);
        }
    }

    #[test]
    fn word_exclusion_guards() {
        // Digit-valued diff is ValueDivergence's lane — unchanged.
        let timeout = evaluate("the API timeout is 30 seconds", "the API timeout is 90 seconds");
        assert_eq!(timeout.kind, ConflictCueKind::ValueDivergence);

        // Cross-entity pure-digit tails — the RCA's false-positive
        // class — must stay none.
        assert_eq!(evaluate("Sarah Chen 3", "Sarah Chen 7").kind, ConflictCueKind::None);

        // Single shared leading token is not a substantial anchor.
        assert_eq!(
            evaluate("the deploy pipeline is green", "the build server is fast").kind,
            ConflictCueKind::None
        );

        // Anchor fraction below half the longer stream stays none.
        assert_eq!(
            evaluate("the team met", "the team shipped four features early today").kind,
            ConflictCueKind::None
        );

        // Asymmetric negation with low claim similarity stays none —
        // never downgrades into cue 4.
        assert_eq!(
            evaluate("Bob lives in Paris", "the deploy pipeline is not green").kind,
            ConflictCueKind::None
        );
    }

    #[test]
    fn word_exclusion_does_not_steal_stronger_cues() {
        let negated = evaluate("Riley Nakamura lives in Lisbon", "Riley Nakamura does not live in Lisbon");
        assert_eq!(negated.kind, ConflictCueKind::NegationAsymmetry);

        let marker = evaluate(
            "use the staging endpoint for uploads",
            "the staging endpoint for uploads is deprecated",
        );
        assert_eq!(marker.kind, ConflictCueKind::MarkerRevision);
    }

    #[test]
    fn contradiction_tier_classifier() {
        // Tier 1 is the typed-KGFact lane, produced elsewhere — this
        // screen never emits it, so no variant maps to 1.
        assert_eq!(ConflictCueKind::ValueDivergence.contradiction_tier(), Some(3));
        assert_eq!(ConflictCueKind::NegationAsymmetry.contradiction_tier(), Some(2));
        assert_eq!(ConflictCueKind::MarkerRevision.contradiction_tier(), Some(2));
        assert_eq!(ConflictCueKind::WordExclusion.contradiction_tier(), Some(2));
        assert_eq!(ConflictCueKind::None.contradiction_tier(), None);
        // Wire-stable string.
        assert_eq!(ConflictCueKind::WordExclusion.as_str(), "word_exclusion");
    }

    #[test]
    fn pinned_score_bits() {
        let v1 = evaluate("the API timeout is 30 seconds", "the API timeout is 90 seconds");
        assert_eq!(v1.score.to_bits(), (5.0f32 / 6.0f32).to_bits());

        let v2 = evaluate("Bob lives in Paris", "Bob does not live in Paris");
        assert_eq!(v2.kind, ConflictCueKind::NegationAsymmetry);
        let expected = shingle_similarity::similarity("bob lives in paris", "bob does live in paris");
        assert_eq!(v2.score.to_bits(), expected.to_bits());

        // WordExclusion scores are borderline + band_width * anchor
        // fraction (anchor tokens / longer stream length), computed in
        // f32 in this exact op order. Pinned per corpus class.
        let we_score = |anchor: usize, total: usize| -> f32 {
            (BORDERLINE_THRESHOLD + WORD_EXCLUSION_BAND_WIDTH * (anchor as f32 / total as f32))
                .min(WORD_EXCLUSION_CEILING)
        };
        // employer: anchor 4 of 6 tokens.
        let employer = evaluate(
            "Riley Nakamura works at Acme Robotics.",
            "Riley Nakamura works at Northwind Analytics.",
        );
        assert_eq!(employer.kind, ConflictCueKind::WordExclusion);
        assert_eq!(employer.score.to_bits(), we_score(4, 6).to_bits());
        // city: anchor 4 of 5 tokens.
        let city = evaluate("Riley Nakamura lives in Lisbon.", "Riley Nakamura lives in Toronto.");
        assert_eq!(city.kind, ConflictCueKind::WordExclusion);
        assert_eq!(city.score.to_bits(), we_score(4, 5).to_bits());
        // role: anchor 3 of 6 tokens ("a" vs "an" diverges at index 3).
        let role = evaluate(
            "Riley Nakamura is a staff engineer.",
            "Riley Nakamura is an engineering manager.",
        );
        assert_eq!(role.kind, ConflictCueKind::WordExclusion);
        assert_eq!(role.score.to_bits(), we_score(3, 6).to_bits());
        // language: anchor 4 of 5 tokens.
        let language = evaluate(
            "Riley Nakamura primarily writes Swift.",
            "Riley Nakamura primarily writes Rust.",
        );
        assert_eq!(language.kind, ConflictCueKind::WordExclusion);
        assert_eq!(language.score.to_bits(), we_score(4, 5).to_bits());
    }
}
