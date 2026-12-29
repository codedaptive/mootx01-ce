//! `escape_like_literal`: make a string match itself under the LIKE rule.

/// `text` with every `%`, `_` and `escape` character preceded by `escape`, so
/// that `StoragePredicate::LikePattern(column, escape_like_literal(text, escape),
/// Some(escape))` matches `text` literally (ASCII case aside), and
/// `format!("%{}%", escape_like_literal(text, escape))` matches values that
/// contain it.
pub fn escape_like_literal(text: &str, escape: char) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c == '%' || c == '_' || c == escape {
            out.push(escape);
        }
        out.push(c);
    }
    out
}
