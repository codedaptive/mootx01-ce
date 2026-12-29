//! Shared helpers for the `cli` unit tests: argv builders over `parse` and
//! `resolve_argv0_dispatch`.

use super::{parse, resolve_argv0_dispatch, Command, UsageError};

pub(super) fn p(s: &[&str]) -> Result<Command, UsageError> {
    let v: Vec<String> = s.iter().map(|x| x.to_string()).collect();
    parse(&v)
}

/// Dispatch with stdin on a terminal.
pub(super) fn dispatch(argv0: &str, args: &[&str]) -> Vec<String> {
    dispatch_stdin(argv0, args, false)
}

/// Dispatch with an explicit stdin kind (`true` = pipe).
pub(super) fn dispatch_stdin(argv0: &str, args: &[&str], stdin_is_pipe: bool) -> Vec<String> {
    let v: Vec<String> = args.iter().map(|x| x.to_string()).collect();
    resolve_argv0_dispatch(argv0, &v, stdin_is_pipe)
}

pub(super) fn strings(s: &[&str]) -> Vec<String> {
    s.iter().map(|x| x.to_string()).collect()
}
