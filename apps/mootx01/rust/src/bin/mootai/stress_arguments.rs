//! `stress_arguments`: the stress process's arguments, rewritten from the bench's.

use super::bench_flag_takes_value::bench_flag_takes_value;

/// Reads flag-position tokens as the parser does, splitting at the first `=`.
/// Replaces `--stress` or `--stress=` with `--hold` and keeps either hold form.
/// Drops `--gpu-first` and its value: a nonempty attached value belongs to that
/// token alone; an empty or absent attached value consumes the next token.
/// Other value options copy that next token verbatim, or keep only the token
/// when its attached value is nonempty. Keeps the bench subcommand and adds a
/// Windows parent before a flag-position `--` (or at the end), leaving the
/// delimiter and all forwarded model arguments unchanged.
pub(super) fn stress_arguments(arguments: &[String], parent: Option<u32>) -> Vec<String> {
    let mut arguments = arguments.iter().peekable();
    let mut kept: Vec<String> = arguments.next().cloned().into_iter().collect();
    while let Some(flag) = arguments.next_if(|flag| flag.as_str() != "--") {
        let (name, attached) = flag.split_once('=').map_or((flag.as_str(), None), |(name, value)| (name, Some(value)));
        let separate_value = bench_flag_takes_value(name) && attached.unwrap_or("").is_empty();
        if name == "--gpu-first" {
            if separate_value { arguments.next(); }
            continue;
        }
        kept.push(if name == "--stress" { "--hold".to_string() } else { flag.clone() });
        if separate_value { kept.extend(arguments.next().cloned()); }
    }
    if let Some(parent) = parent {
        kept.extend(["--parent".to_string(), parent.to_string()]);
    }
    kept.extend(arguments.cloned());
    kept
}

#[cfg(test)]
#[path = "stress_arguments_tests.rs"]
mod tests;
