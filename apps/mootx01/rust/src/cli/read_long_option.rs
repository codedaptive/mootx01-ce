//! `read_long_option`: split a declared long option and read its value.

use super::{unexpected, Args, UsageError};

/// Read a declared long option before matching flags or positional arguments.
/// Only names in `value_options` or `flags` split at the first `=`. Empty
/// attached values act as bare options; separate values may be empty or `-`,
/// but may not otherwise start with a dash. Undeclared tokens stay verbatim.
pub(super) fn read_long_option<'a>(
    arg: &'a str,
    it: &mut Args,
    cmd: &str,
    value_options: &[&str],
    flags: &[&str],
) -> Result<(&'a str, Option<String>), UsageError> {
    let (name, attached) = match arg.split_once('=') {
        Some((name, value)) if value_options.contains(&name) || flags.contains(&name) => {
            (name, (!value.is_empty()).then_some(value))
        }
        _ => (arg, None),
    };
    if flags.contains(&name) && attached.is_some() {
        return Err(unexpected(arg, cmd));
    }
    let value = if value_options.contains(&name) {
        Some(match attached {
            Some(value) => value.to_string(),
            None => it
                .next()
                .filter(|value| !value.starts_with('-') || value.as_str() == "-")
                .cloned()
                .ok_or_else(|| UsageError(format!("Error: '{name}' requires a value.")))?,
        })
    } else {
        None
    };
    Ok((name, value))
}

#[cfg(test)]
#[path = "read_long_option_tests.rs"]
mod tests;
