use crate::arguments::Arguments;
use crate::usage_error::UsageError;
use crate::USAGE;

/// Parse the argument vector (already stripped of argv[0]).
///
/// Refuses three shapes:
/// a `--db` with no value; a `--db` whose value begins with `--` (the operator
/// meant a flag and lost it to the value slot); and a repeated `--db` (two
/// estates named, neither of them unambiguously the one wanted — last-wins
/// silently serves the wrong estate).
pub fn parse_arguments<I: IntoIterator<Item = String>>(args: I) -> Result<Arguments, UsageError> {
    let mut parsed = Arguments::default();
    let mut it = args.into_iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--db" => {
                if parsed.db.is_some() {
                    return Err(UsageError(format!("aria-mcp: --db given twice\n{USAGE}")));
                }
                match it.next() {
                    Some(value) if !value.starts_with("--") => parsed.db = Some(value),
                    Some(value) => {
                        return Err(UsageError(format!(
                            "aria-mcp: --db requires an estate name, got the flag {value:?}\n{USAGE}"
                        )))
                    }
                    None => {
                        return Err(UsageError(format!("aria-mcp: --db requires a value\n{USAGE}")))
                    }
                }
            }
            "--in-memory" => parsed.in_memory = true,
            "--help" | "-h" => parsed.help = true,
            other => {
                return Err(UsageError(format!(
                    "aria-mcp: unexpected argument {other:?}\n{USAGE}"
                )))
            }
        }
    }
    Ok(parsed)
}

#[cfg(test)]
#[path = "parse_arguments/parse_arguments_tests.rs"]
mod tests;
