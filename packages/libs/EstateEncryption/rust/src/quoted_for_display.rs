//! Quotes one entry of a list joined into display text.

use crate::escaped_for_display;

/// One entry of a list joined into display text (R-67): `escaped_for_display`
/// of `text`, with every `"` written `\"`, the whole wrapped in `"`. A space or
/// `=` inside the entry is then never ambiguous with the separators around it.
/// The escapes that can appear are `\\`, `\"` and `\u{XXXX}`, each with one
/// reading, so two different inputs never quote to the same text. The quote is
/// applied after the escape, so the `\` it writes is not escaped again.
pub fn quoted_for_display(text: &str) -> String {
    format!("\"{}\"", escaped_for_display(text).replace('"', "\\\""))
}
