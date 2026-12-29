//! `is_swift_whitespace`: Swift's `CharacterSet.whitespaces`, newlines excluded.

/// Whether a char is in Swift's CharacterSet.whitespaces (used by normalize_subject).
///
/// Swift's .whitespaces includes: SPACE (U+0020), TAB (U+0009), and other Unicode
/// category Zs characters (NO-BREAK SPACE U+00A0, EN QUAD U+2000–EM SPACE U+2003, etc.).
/// It does NOT include newlines (\n, \r, \r\n), which are in .newlines and
/// .whitespacesAndNewlines but NOT in .whitespaces.
///
/// Not Rust's `split_whitespace`: that splits on newlines, which this set excludes.
pub(super) fn is_swift_whitespace(c: char) -> bool {
    matches!(c,
        // ASCII space and tab — the primary Swift .whitespaces members.
        '\u{0009}' | '\u{0020}' |
        // Unicode Zs category (space separators) — all in Swift's .whitespaces.
        '\u{00A0}' | // NO-BREAK SPACE
        '\u{1680}' | // OGHAM SPACE MARK
        '\u{2000}' | // EN QUAD
        '\u{2001}' | // EM QUAD
        '\u{2002}' | // EN SPACE
        '\u{2003}' | // EM SPACE
        '\u{2004}' | // THREE-PER-EM SPACE
        '\u{2005}' | // FOUR-PER-EM SPACE
        '\u{2006}' | // SIX-PER-EM SPACE
        '\u{2007}' | // FIGURE SPACE
        '\u{2008}' | // PUNCTUATION SPACE
        '\u{2009}' | // THIN SPACE
        '\u{200A}' | // HAIR SPACE
        '\u{202F}' | // NARROW NO-BREAK SPACE
        '\u{205F}' | // MEDIUM MATHEMATICAL SPACE
        '\u{3000}'   // IDEOGRAPHIC SPACE
    )
}
