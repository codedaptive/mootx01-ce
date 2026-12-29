//! `option_value`: one option's value, attached or separate.

/// Reads a declared option's nonempty attached value verbatim. An empty `=`
/// falls back to a separate token, which may be empty or `-`, but must not
/// otherwise start with a dash.
pub(super) fn option_value(flag: &str, attached: Option<&str>, arguments: &mut impl Iterator<Item = String>) -> Result<String, String> {
    if let Some(value) = attached.filter(|value| !value.is_empty()) { return Ok(value.to_string()); }
    arguments.next().filter(|value| value == "-" || !value.starts_with('-'))
        .ok_or_else(|| format!("missing value for {flag}"))
}

#[cfg(test)]
#[path = "option_value_tests.rs"]
mod tests;
