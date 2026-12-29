// token_compaction/normalize_unicode_punctuation.rs
//
// `normalize_unicode_punctuation`: Fixed decorative-Unicode → ASCII map (rule 4).

/// Fixed decorative-Unicode → ASCII map (rule 4).
pub fn normalize_unicode_punctuation(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\u{2018}' | '\u{2019}' | '\u{201B}' => out.push('\''),
            '\u{201C}' | '\u{201D}' | '\u{201F}' => out.push('"'),
            '\u{2013}' | '\u{2014}' | '\u{2015}' => out.push('-'),
            '\u{2026}' => out.push_str("..."),
            '\u{00A0}' | '\u{2007}' | '\u{202F}' => out.push(' '),
            _ => out.push(ch),
        }
    }
    out
}
