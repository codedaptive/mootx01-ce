//! commands/query/parse_kv_args.rs — `--key value` pairs to the tool's JSON
//! arguments object.

/// `--key value` pairs → JSON object. Values that parse as JSON (numbers,
/// bools, arrays, objects, quoted strings) are taken as such; anything else
/// is a string.
///
/// ## Conformance rules
/// (shared vector `apps/mootx01/Tests/Fixtures/query_tool_arguments.json`)
///
/// - A leading bare `--` is skipped (bash-style option terminator). This lets
///   `mootx01 query moot_tool -- --key value` work correctly.
/// - A bare `--` at any position other than the leading slot is rejected with
///   a named error (empty key), matching the intent of flag validation.
/// - A bare value (no `--` prefix) is rejected with an error.
/// - Flag-style: `--key` followed by another `--` argument or end-of-args
/// sets `key = true`.
pub(super) fn parse_kv_args(args: &[String]) -> Result<serde_json::Value, String> {
    let mut obj = serde_json::Map::new();
    // Skip a leading bare "--" (bash-style option terminator).
    // `mootx01 query moot_tool -- --key value` is idiomatic shell; without
    // this skip, strip_prefix("--") on "--" yields an empty key that silently
    // swallows the next argument as its value.
    let args = if args.first().map(|s| s.as_str()) == Some("--") {
        &args[1..]
    } else {
        args
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let Some(key) = a.strip_prefix("--") else {
            return Err(format!(
                "mootx01 query: expected '--key value' pairs, got '{a}'."
            ));
        };
        if key.is_empty() {
            // A non-leading bare "--": the leading-separator skip above consumed
            // the first one. Any further "--" is a usage error.
            return Err(
                "mootx01 query: bare '--' is only valid as the leading separator.".to_string(),
            );
        }
        // Flag-style: if the next token is absent or begins with "--", treat
        // the current key as a boolean flag (value = true).
        let value = match it.as_slice().first() {
            Some(next) if !next.starts_with("--") => {
                let raw = it.next().unwrap();
                serde_json::from_str::<serde_json::Value>(raw)
                    .unwrap_or_else(|_| serde_json::Value::String(raw.clone()))
            }
            _ => serde_json::Value::Bool(true),
        };
        obj.insert(key.to_string(), value);
    }
    Ok(serde_json::Value::Object(obj))
}
