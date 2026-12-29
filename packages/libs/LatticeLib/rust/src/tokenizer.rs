// tokenizer.rs — UAX #29 word-boundary tokenization
//
// Word boundaries are UAX #29, via the `unicode-segmentation` crate
// (`unicode_words`).
//
// UAX #29 keeps an ASCII colon inside a word (MidLetter punctuation), so the
// tokenizer splits on ':' after segmentation.
//
// The tokenizer returns only non-empty word tokens, dropping whitespace,
// punctuation, and word separators.

use unicode_segmentation::UnicodeSegmentation;

/// Tokenize a string into Unicode words (UAX #29).
/// Whitespace, punctuation, and separators are dropped; tokens returned in
/// input order.
pub fn tokenize(text: &str) -> Vec<String> {
    text.unicode_words()
        .flat_map(|word| word.split(':'))
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_on_whitespace() {
        let tokens = tokenize("computer science");
        assert_eq!(tokens, vec!["computer", "science"]);
    }

    #[test]
    fn drops_punctuation() {
        let tokens = tokenize("hello, world!");
        assert_eq!(tokens, vec!["hello", "world"]);
    }

    #[test]
    fn empty_input() {
        assert!(tokenize("").is_empty());
    }

    #[test]
    fn whitespace_only() {
        assert!(tokenize("   ").is_empty());
    }

    #[test]
    fn single_word() {
        assert_eq!(tokenize("chemistry"), vec!["chemistry"]);
    }

    #[test]
    fn matches_foundation_by_words_for_ascii_colon() {
        assert_eq!(
            tokenize("TASK:VERIFY|FILES:hydration.rs"),
            vec!["TASK", "VERIFY", "FILES", "hydration.rs"]
        );
    }

    // Swift twin: "multiple scripts are tokenized" in TextPrimitivesTests.swift.
    #[test]
    fn multi_script_handled() {
        assert_eq!(tokenize("Hello, мир!"), vec!["Hello", "мир"]);
    }

    // Swift twin: tokenizeIsDeterministic in TextPrimitivesTests.swift.
    #[test]
    fn tokenize_is_deterministic() {
        let first = tokenize("the quick brown fox");
        let second = tokenize("the quick brown fox");
        assert_eq!(first, second);
        assert_eq!(first, vec!["the", "quick", "brown", "fox"]);
    }
}
