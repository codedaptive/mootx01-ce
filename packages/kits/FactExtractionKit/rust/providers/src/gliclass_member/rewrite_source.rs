//! The source rewrite every GLiClass member prompt starts from.
/// The GLiClass members were trained on text with every `<<` written `< <`,
/// so the span is rewritten the same way before their prompt is built: left
/// to right, non-overlapping (Python `str.replace`), `<<<` becoming `< <<`.
/// The prompt markers `<<LABEL>>` and `<<SEP>>` therefore never reach the
/// runtime from source text. Swift: `RuntimeFactFinders.rewrite`.
pub fn rewrite_source(text: &str) -> String {
    text.replace("<<", "< <")
}
