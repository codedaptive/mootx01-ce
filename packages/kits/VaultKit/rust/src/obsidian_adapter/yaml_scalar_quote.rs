//! `yaml_scalar_quote`: a frontmatter value as a safe YAML scalar, with its private `yaml_char_needs_quoting`.

/// Emit a YAML scalar that safely contains `value` within its own
/// frontmatter key — no matter what characters the value carries.
///
/// A value is emitted bare when it contains ONLY printable ASCII characters
/// that are safe as YAML unquoted scalars (no newlines, no colon, no `#`,
/// no leading/trailing whitespace, no YAML indicator characters). All other
/// values are wrapped in double quotes with minimal escaping:
///   - `\` → `\\`
///   - `"` → `\"`
///   - LF → `\n`
///   - CR → `\r`
///   - TAB → `\t`
///   - Control characters (U+0000–U+001F, U+007F) → `\uXXXX`
///
/// Legitimate values round-trip verbatim: the quoted form reads back via
/// `decode_yaml_double_quoted` as exactly the original string.
pub(crate) fn yaml_scalar_quote(value: &str) -> String {
    // Fast path: check whether the value can be emitted as a bare scalar.
    let needs_quoting = value.is_empty()
        || value.chars().any(yaml_char_needs_quoting)
        || value.starts_with(char::is_whitespace)
        || value.ends_with(char::is_whitespace);

    if !needs_quoting {
        return value.to_owned();
    }

    // Double-quoted form: wrap and escape minimally.
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"'  => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || c as u32 == 0x7F => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Returns `true` when a character must cause the surrounding YAML value to
/// be quoted.
fn yaml_char_needs_quoting(c: char) -> bool {
    // Control characters (U+0000–U+001F, U+007F) — newline is the injection vector.
    if (c as u32) < 0x20 || c as u32 == 0x7F {
        return true;
    }
    // YAML indicator characters that are not safe in bare scalars.
    // A colon embedded in a value is conservatively quoted so `key: ` patterns
    // within values cannot be mistaken for additional frontmatter keys.
    matches!(c,
        ':' | '#' | '{' | '}' | '[' | ']' | '|' | '>' | '!' | '&'
        | '*' | '\'' | '"' | '%' | '@' | '`'
    )
}
