//! Query precision — the discriminative re-rank signal (the precision step of
//! PreciseRecall, CognitionKit).
//!
//! A coarse hybrid grab (BM25 + vector) keeps recall high but cannot tell
//! near-duplicates apart: "the indemnity was 46 million marks" and "the
//! indemnity was 11 million marks" share almost every shingle. The piece that
//! separates them is the DISTINCTIVE token — the number, the proper noun — that
//! the query names and only one candidate contains.
//!
//! `query_precision` composes two pure, deterministic signals into one score in
//! `[0, 1]`:
//!   1. content-word match rate — the fraction of the query's CONTENT words
//!      (non-stopword, non-question-word) present in the candidate.
//!   2. a discriminative exact-match bonus — of the query's DISTINCTIVE tokens
//!      (numbers and proper nouns), the fraction present verbatim, scaled by a
//!      bounded bonus.
//!
//! Total: every input yields a finite score; an empty query or empty candidate
//! yields 0. Deterministic: no locale-sensitive transform beyond `to_lowercase()`
//! (ASCII-folded; pinned by the ASCII conformance vectors), no clock, no RNG.
//
// Over 150 lines: the inline tests, which stay in the module root so their test IDs hold.

mod default_distinctive_bonus;
mod stopwords;
mod word_tokens;
mod distinctive_tokens;
mod has_distinctive_tokens;
mod containment_satisfied;

use std::collections::BTreeSet;

use stopwords::STOPWORDS;

pub use default_distinctive_bonus::DEFAULT_DISTINCTIVE_BONUS;
pub use word_tokens::word_tokens;
pub use distinctive_tokens::distinctive_tokens;
pub use has_distinctive_tokens::has_distinctive_tokens;
pub use containment_satisfied::containment_satisfied;

/// Precision of `candidate` as an answer to `query`, in `[0, 1]`.
///
/// `score = clamp(content_match + bonus * distinctive_rate)`. Pure, total,
/// deterministic; returns 0 when either side is empty.
pub fn query_precision(query: &str, candidate: &str, distinctive_bonus: f32) -> f32 {
    let bonus = distinctive_bonus.clamp(0.0, 1.0);
    let candidate_tokens: BTreeSet<String> = word_tokens(candidate).into_iter().collect();
    let query_tokens = word_tokens(query);
    if query_tokens.is_empty() || candidate_tokens.is_empty() {
        return 0.0;
    }

    // 1. LEAD SIGNAL — content-word match rate. Drop stopwords/question words;
    //    if the query is all stopwords (degenerate), fall back to the full
    //    token set so the signal is never undefined.
    let content_query: Vec<String> = query_tokens
        .iter()
        .filter(|t| !STOPWORDS.contains(&t.as_str()))
        .cloned()
        .collect();
    let effective_query: BTreeSet<String> = if content_query.is_empty() {
        query_tokens.iter().cloned().collect()
    } else {
        content_query.into_iter().collect()
    };
    let matched_content = effective_query
        .iter()
        .filter(|t| candidate_tokens.contains(*t))
        .count();
    let content_match = matched_content as f32 / effective_query.len() as f32;

    // 2. BONUS — distinctive-token match rate, scaled by `bonus`. 0 (not
    //    undefined) when the query names no distinctive token.
    let distinctive = distinctive_tokens(query);
    let distinctive_rate = if distinctive.is_empty() {
        0.0
    } else {
        let matched = distinctive
            .iter()
            .filter(|t| candidate_tokens.contains(*t))
            .count();
        matched as f32 / distinctive.len() as f32
    };

    (content_match + bonus * distinctive_rate).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_sides_score_zero() {
        assert_eq!(query_precision("", "anything", DEFAULT_DISTINCTIVE_BONUS), 0.0);
        assert_eq!(query_precision("anything", "", DEFAULT_DISTINCTIVE_BONUS), 0.0);
    }

    #[test]
    fn distinctive_number_separates_near_duplicates() {
        // "46" is distinctive; only the candidate that contains it gets the bonus.
        let q = "the indemnity was 46 million marks";
        let hit = query_precision(q, "the indemnity was 46 million marks", DEFAULT_DISTINCTIVE_BONUS);
        let miss = query_precision(q, "the indemnity was 11 million marks", DEFAULT_DISTINCTIVE_BONUS);
        assert!(hit > miss, "distinctive number must lift the matching candidate");
    }

    #[test]
    fn distinctive_tokens_pick_numbers_and_proper_nouns() {
        let d = distinctive_tokens("what was the Versailles indemnity of 46 million");
        assert!(d.contains("versailles"));
        assert!(d.contains("46"));
        assert!(!d.contains("indemnity")); // common lowercase word, not distinctive
    }

    #[test]
    fn stopwords_dropped_from_lead_signal() {
        // All query content words present → content_match 1.0.
        let s = query_precision("what is the reserve value", "the reserve value is large", DEFAULT_DISTINCTIVE_BONUS);
        assert!((s - 1.0).abs() < 1e-6, "expected full content match, got {s}");
    }

    #[test]
    fn has_distinctive_tokens_detects_numbers_and_proper_nouns() {
        assert!(has_distinctive_tokens("the indemnity was 46 million marks"));
        assert!(has_distinctive_tokens("the treaty of Versailles"));
        assert!(has_distinctive_tokens("Q3 revenue report"));
        // Plain lowercase words only — no distinctive tokens.
        assert!(!has_distinctive_tokens("the quick brown fox"));
        assert!(!has_distinctive_tokens("what is the indemnity"));
        assert!(!has_distinctive_tokens(""));
    }

    // Sentence-initial stopwords ("What", "Who", "The") must NOT be treated as
    // distinctive proper nouns: otherwise the moot_recall_precise gate would
    // suppress all results for sentence queries, since no candidate contains
    // "what", "the", or "who" as a literal token.
    #[test]
    fn sentence_initial_stopwords_are_not_distinctive() {
        // "What" — sentence-initial stopword with uppercase. Must NOT be distinctive.
        assert!(
            !has_distinctive_tokens("What is the indemnity"),
            "'What' is a stopword: sentence-initial uppercase must not be classified as distinctive"
        );
        assert!(
            !has_distinctive_tokens("Who signed the treaty"),
            "'Who' is a stopword: must not be classified as distinctive"
        );
        assert!(
            !has_distinctive_tokens("The reserve value of the fund"),
            "'The' is a stopword: sentence-initial uppercase must not be classified as distinctive"
        );
        // The proper noun survives even when query begins with a stopword.
        assert!(
            has_distinctive_tokens("What happened at Versailles"),
            "'Versailles' is a non-stopword proper noun — still distinctive"
        );
        // A number in a sentence with leading stopword is still distinctive.
        assert!(
            has_distinctive_tokens("What is the 46 million marks indemnity"),
            "numeric token '46' is always distinctive"
        );
    }

    // Gate regression: a sentence-form query that begins with "What" must yield
    // candidate hits, not 0 results (distinctive_tokens must not return {"what"}).
    #[test]
    fn sentence_query_does_not_suppress_candidates() {
        // "What is the indemnity": no distinctive tokens, so the gate passes.
        let q = "What is the indemnity";
        assert!(
            containment_satisfied(q, &["the indemnity was 46 million marks", "indemnity clause"]),
            "sentence query with no distinctive tokens must not suppress candidates"
        );
        // A proper noun IS distinctive and still applies the gate correctly.
        let q2 = "What is the Versailles indemnity";
        assert!(
            containment_satisfied(
                q2,
                &["the Versailles indemnity was imposed in 1919", "the Berlin clause"]
            ),
            "Versailles is distinctive; a candidate containing it satisfies the gate"
        );
        // Proper noun in query but NO candidate contains it → gate fires.
        assert!(
            !containment_satisfied(
                "What is the Versailles indemnity",
                &["the Berlin clause", "no proper noun here"]
            ),
            "Versailles distinctive token absent from all candidates → gate fires"
        );
    }

    #[test]
    fn containment_satisfied_no_distinctive_always_true() {
        // Generic query — gate cannot fire; result is always satisfied.
        assert!(containment_satisfied("what is the indemnity", &["anything at all", "another result"]));
        // Empty candidates is also satisfied when no distinctive tokens.
        assert!(containment_satisfied("what is the indemnity", &[]));
    }

    #[test]
    fn containment_satisfied_partial_match_passes() {
        // "46" is distinctive; one candidate contains it.
        assert!(containment_satisfied(
            "indemnity 46 million",
            &["indemnity was 11 million", "indemnity was 46 million"],
        ));
    }

    #[test]
    fn containment_satisfied_no_match_fires() {
        // "46" is distinctive; neither candidate contains it.
        assert!(!containment_satisfied(
            "indemnity 46 million",
            &["indemnity was 11 million", "indemnity was 23 million"],
        ));
        // Empty candidates with a distinctive query also fires.
        assert!(!containment_satisfied("Versailles treaty", &[]));
    }
}
