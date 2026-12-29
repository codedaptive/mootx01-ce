// token_compaction.rs
//
// The token-compaction transform and the token-count
// estimator (SUBSTRATEML_SPEC § 5.30). BIT-IDENTICAL output is required for every input
// (conformance vectors in token_compaction_conformance.rs).
//
// Everything here is fixed-table, integer, and ASCII-case arithmetic — no
// locale, no Unicode case folding beyond the fixed decorative-punctuation
// map. Rule rationale: §5.3 priority order; conservative drop tables;
// fidelity guards.
//
// This root is over 150 lines only because of its inline tests.

mod compact;
mod estimate_token_count;
mod is_clause_punct;
mod is_strippable_punct;
mod lowercase_core;
mod migrate;
mod normalize_unicode_punctuation;
mod phrase_match;
mod phrases;
mod recapitalize_sentences;
mod stopwords;
mod trailing_punctuation;

pub use compact::compact;
pub use estimate_token_count::estimate_token_count;
pub use normalize_unicode_punctuation::normalize_unicode_punctuation;
pub use recapitalize_sentences::recapitalize_sentences;

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn drops_articles_and_fillers() {
        assert_eq!(compact("the cat sat on a mat"), "Cat sat on mat");
        assert_eq!(compact("this is really very important"), "This important");
    }

    #[test]
    fn drops_bare_copulas() {
        assert_eq!(compact("my favorite color is blue"), "My favorite color blue");
    }

    #[test]
    fn negation_survives() {
        let out = compact("I really do not want the deluxe package");
        assert!(out.contains("not"));
        assert!(!out.contains("really"));
        assert_eq!(out, "I do not want deluxe package");
    }

    #[test]
    fn contracted_negation_survives() {
        assert_eq!(
            compact("She doesn't like the very loud music"),
            "She doesn't like loud music"
        );
    }

    #[test]
    fn quantifiers_survive() {
        assert_eq!(compact("all of the tests pass"), "All of tests pass");
        assert_eq!(compact("never delete the audit log"), "Never delete audit log");
    }

    #[test]
    fn numbers_and_dates_survive() {
        assert_eq!(
            compact("The meeting moved from Tuesday, March 3rd to Thursday, March 5th"),
            "Meeting moved from Tuesday, March 3rd to Thursday, March 5th"
        );
    }

    #[test]
    fn entities_survive() {
        assert_eq!(
            compact("Sarah will send out the updated calendar invites"),
            "Sarah will send out updated calendar invites"
        );
    }

    #[test]
    fn perfect_auxiliaries_compress() {
        assert_eq!(
            compact("The meeting has been moved to Thursday"),
            "Meeting moved to Thursday"
        );
    }

    #[test]
    fn verbose_rewrites() {
        assert_eq!(compact("call me in order to confirm"), "Call me to confirm");
        assert_eq!(
            compact("delayed due to the fact that the vendor slipped"),
            "Delayed because vendor slipped"
        );
        assert_eq!(
            compact("please make sure to update your travel plans"),
            "Update your travel plans"
        );
    }

    #[test]
    fn phrase_rewrite_carries_punctuation() {
        assert_eq!(compact("The invoice has been paid."), "Invoice paid.");
    }

    #[test]
    fn unicode_punctuation_normalizes() {
        assert_eq!(
            compact("the \u{201C}quoted\u{201D} value \u{2014} right"),
            "\"quoted\" value - right"
        );
        assert_eq!(compact("wait\u{2026} done"), "Wait... done");
    }

    #[test]
    fn whitespace_collapses() {
        assert_eq!(compact("one   two\n\n\nthree\t four"), "One two three four");
        assert_eq!(compact("  padded  "), "Padded");
    }

    #[test]
    fn punctuation_migrates_on_drop() {
        assert_eq!(compact("first the, second"), "First, second");
    }

    #[test]
    fn sentence_recapitalization() {
        assert_eq!(compact("the plan works. the team agrees."), "Plan works. Team agrees.");
    }

    #[test]
    fn empty_and_determinism() {
        assert_eq!(compact(""), "");
        assert_eq!(compact("   "), "");
        assert_eq!(
            compact("The quick brown fox, really."),
            compact("The quick brown fox, really.")
        );
    }

    #[test]
    fn all_stopwords_compact_to_empty() {
        assert_eq!(compact("the a an really"), "");
    }

    // Estimator

    #[test]
    fn estimator_empty_is_zero() {
        assert_eq!(estimate_token_count(""), 0);
    }

    #[test]
    fn estimator_known_values() {
        assert_eq!(estimate_token_count("Favorite color blue."), 5);
        assert_eq!(estimate_token_count("hi"), 1);
    }

    #[test]
    fn estimator_monotone_growth() {
        let short = estimate_token_count("Quarterly planning meeting moved.");
        let long = estimate_token_count(
            "Quarterly planning meeting moved Tuesday March 3 to Thursday March 5; \
             4th floor conference room under renovation.",
        );
        assert!(long > short);
        assert!(short >= 1);
    }

    #[test]
    fn estimator_utf8_bytes() {
        assert_eq!(estimate_token_count("café"), 1);
    }
}
