// codechi:test zut
use super::default_keyword_tokens;

/// The whole-string lowering the scan must reproduce byte for byte.
fn whole_string_reference(text: &str) -> Vec<String> {
    let lowered = text.to_lowercase().replace('\u{03C2}', "\u{03C3}");
    lowered
        .split(|c: char| !(c.is_alphabetic() || c.is_ascii_digit()))
        .filter(|token| !token.is_empty())
        .map(str::to_owned)
        .collect()
}

#[test]
fn per_char_scan_matches_whole_string_lowering() {
    let pieces = [
        "", "a", "Z", "9", " ", "-", "İ", "ΣΑΣ", "Σ", "ς", "σ", "ẞ", "\u{212A}", "Ω", "é",
        "e\u{0301}", "हि", "٣", "👍", "\u{200D}", "Ǆ", "ﬃ", "ΐ", "Ⅻ",
    ];
    for a in pieces {
        for b in pieces {
            for c in pieces {
                let text = format!("{a}{b}{c}");
                assert_eq!(default_keyword_tokens(&text), whole_string_reference(&text), "{text:?}");
            }
        }
    }
}
