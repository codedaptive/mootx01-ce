/// The JSONPath of a member named by the CALLER (an unknown key, an unknown
/// signal field). The name is never parsed: an ASCII identifier renders as
/// `<parent>.<name>`, anything else as RFC 9535 bracket notation
/// `<parent>['<name>']` with `\\`, `'` and control characters escaped, so a
/// key such as `a|b`, `$x`, `arguments` or the empty string names itself.
/// [`json_path`](fn@super::json_path) keeps the result as it is (leading `$`).
pub fn json_path_member(name: &str, parent: &str) -> String {
    let shorthand = name.chars().next().is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if shorthand {
        return format!("{parent}.{name}");
    }
    let mut escaped = String::with_capacity(name.len());
    for c in name.chars() {
        match c {
            '\\' => escaped.push_str("\\\\"),
            '\'' => escaped.push_str("\\'"),
            '\u{08}' => escaped.push_str("\\b"),
            '\u{0C}' => escaped.push_str("\\f"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            c if (c as u32) < 0x20 => escaped.push_str(&format!("\\u{:04x}", c as u32)),
            c => escaped.push(c),
        }
    }
    format!("{parent}['{escaped}']")
}
