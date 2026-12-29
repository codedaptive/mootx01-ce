//! `decode_yaml_double_quoted`: the inverse of `yaml_scalar_quote` for a double-quoted value.

/// Decode a raw YAML value string that may be double-quoted.
///
/// If `raw` starts and ends with `"`, the outer quotes are stripped and the
/// escape sequences that `yaml_scalar_quote` produces are decoded. Non-quoted
/// values (no surrounding `"`) are returned unchanged.
pub(crate) fn decode_yaml_double_quoted(raw: &str) -> String {
    if raw.len() < 2 || !raw.starts_with('"') || !raw.ends_with('"') {
        return raw.to_owned();
    }
    // Strip outer quotes.
    let inner = &raw[1..raw.len() - 1];
    let mut result = String::with_capacity(inner.len());
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            result.push(c);
            continue;
        }
        match chars.next() {
            Some('"')  => result.push('"'),
            Some('\\') => result.push('\\'),
            Some('n')  => result.push('\n'),
            Some('r')  => result.push('\r'),
            Some('t')  => result.push('\t'),
            Some('u')  => {
                // \uXXXX — consume exactly 4 hex digits.
                let hex: String = (0..4).filter_map(|_| chars.next()).collect();
                if let Some(cp) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                    result.push(cp);
                } else {
                    // Malformed — emit as-is.
                    result.push_str("\\u");
                    result.push_str(&hex);
                }
            }
            Some(other) => {
                // Unknown escape — keep both characters.
                result.push('\\');
                result.push(other);
            }
            None => result.push('\\'),
        }
    }
    result
}
