use serde_json::Value;

/// Parse `["--key", "value", …]` pairs with botLink semantics. Called to
/// process the `kv` tokens captured by `mootx01 botlink call`.
///
/// Decode rules (deliberately differ from query's `parse_kv_args`; see below):
/// - Values decoded as i64 when they parse as such; "true"/"false" as bool;
///   everything else is a String. `--limit 1.5` MUST put the STRING "1.5"
///   on the wire (floats stay strings).
/// - Non-`--` positional tokens are silently skipped.
/// - Bare `--` is silently skipped (option terminator, may appear in shell).
/// - Trailing `--flag` with no following value → true.
///
/// Why NOT reuse query::parse_kv_args: query full-JSON-decodes values
/// (floats/arrays/objects) and REJECTS non-`--` positionals with an error.
/// botLink skips positionals silently and decodes only i64 + bool, so its
/// argument contract differs from query's. Parity requires the botLink
/// semantics, not query's.
pub fn parse_kv_arguments(tokens: &[String]) -> Value {
    let mut obj = serde_json::Map::new();
    let mut i = 0;
    while i < tokens.len() {
        let token = &tokens[i];
        // Skip non-`--` positionals silently.
        if !token.starts_with("--") {
            i += 1;
            continue;
        }
        let key = &token[2..];
        // Skip bare "--" (bash-style option terminator).
        if key.is_empty() {
            i += 1;
            continue;
        }
        // Peek at the next token: if absent or starts with "--", treat as flag.
        if i + 1 < tokens.len() && !tokens[i + 1].starts_with("--") {
            let raw = &tokens[i + 1];
            let decoded = decode_kv_value(raw);
            obj.insert(key.to_string(), decoded);
            i += 2;
        } else {
            // Flag-style argument: treat as true.
            obj.insert(key.to_string(), Value::Bool(true));
            i += 1;
        }
    }
    Value::Object(obj)
}

/// Decode a KV value with botLink semantics: i64, then bool, then String.
/// Floats and structured values (arrays, objects) remain strings — the server
/// contract for botLink arguments uses integer and boolean scalars only;
/// complex values should be expressed via `--args` JSON object.
fn decode_kv_value(s: &str) -> Value {
    if let Ok(n) = s.parse::<i64>() {
        return Value::Number(n.into());
    }
    match s {
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        _ => Value::String(s.to_string()),
    }
}
