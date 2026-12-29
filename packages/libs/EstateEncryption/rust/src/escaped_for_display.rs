//! Escapes text for one line of display, and the escape set it uses.

/// Escape `text` for one line of display, so a name read from the file being
/// checked cannot move the cursor, hide text, or break a line in a terminal.
///
/// Walks the Unicode scalars in order. A backslash becomes two backslashes,
/// which keeps the escape injective: a literal `\u{001B}` gives `\\u{001B}`,
/// distinct from the escape of ESC. A scalar in the escape set becomes a
/// backslash, `u`, `{`, four UPPERCASE hex digits, `}`. Every other scalar is
/// copied unchanged.
///
/// The escape set is U+0000-U+001F, U+007F-U+009F, U+061C, U+200E, U+200F,
/// U+2028, U+2029, U+202A-U+202E and U+2066-U+2069: the C0 and C1 controls, the
/// bidi marks, embeddings and isolates that reorder text, and the line and
/// paragraph separators, which break a line exactly as `\n` does. Printable
/// non-ASCII such as `café` or an emoji passes through unchanged.
///
/// Sort on the raw text before calling this: an escaped name sorts differently
/// from the name it came from. A list joined into display text quotes each entry
/// with `quoted_for_display` instead of joining bare escaped entries (R-67).
pub fn escaped_for_display(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c == '\\' {
            out.push_str("\\\\");
        } else if is_escaped_scalar(c) {
            out.push_str(&format!("\\u{{{:04X}}}", c as u32));
        } else {
            out.push(c);
        }
    }
    out
}

pub fn is_escaped_scalar(c: char) -> bool {
    matches!(
        c as u32,
        0x00..=0x1F
            | 0x7F..=0x9F
            | 0x061C
            | 0x200E
            | 0x200F
            | 0x2028..=0x2029
            | 0x202A..=0x202E
            | 0x2066..=0x2069
    )
}
