//! `resolve_argv0_dispatch`: argv0- and stdin-based subcommand dispatch.

use super::{BOTLINK_INVOCATION_NAME, PROXY_INVOCATION_NAME};

/// Resolve argv0- and stdin-based subcommand dispatch. Three routes
/// evaluated in order —
/// see the `cli` module's doc comment for the full rationale.
///
/// Route 1 (mootx01-botLink): NAMESPACING — checked FIRST because it applies
/// to args-carrying invocations too. If basename == mootx01-botLink and the
/// first arg is already "botlink", return args unchanged (no double-prepend).
/// Otherwise prepend "botlink" unconditionally.
///
/// Route 2 (mootx01-proxy): BARE-INVOCATION default — fires only when args is
/// empty AND basename is exactly `mootx01-proxy`.
///
/// Route 3 (bare pipe): when args is empty and stdin is a pipe (not a
/// terminal), return `["serve"]`. An MCP client launches the binary with
/// stdio pipes, so this is how a bare client entry starts the server.
///
/// - Parameters:
///   - argv0: the invoked program path or name (`std::env::args().next()`;
///     may be absolute, relative, or a bare PATH-resolved name).
///   - args: the arguments AFTER argv0.
///   - stdin_is_pipe: true when stdin is not a terminal. Passed in rather
///     than probed here so the function stays pure and unit-testable.
/// - Returns: the modified args slice (or args unchanged when no route
///   fires).
pub fn resolve_argv0_dispatch(argv0: &str, args: &[String], stdin_is_pipe: bool) -> Vec<String> {
    let basename = argv0.rsplit(['/', '\\']).next().unwrap_or(argv0);
    // Route 1: botLink namespacing — evaluated BEFORE the empty-args guard
    // because it fires for args-carrying invocations too.
    if basename == BOTLINK_INVOCATION_NAME {
        // No double-prepend: if the caller already wrote "mootx01-botLink botlink ping",
        // return args as-is so the "botlink" subcommand is not duplicated.
        if args.first().map(|s| s.as_str()) == Some("botlink") {
            return args.to_vec();
        }
        let mut v = vec!["botlink".to_string()];
        v.extend_from_slice(args);
        return v;
    }
    // Explicit args are never rewritten by the bare-invocation routes below.
    if !args.is_empty() {
        return args.to_vec();
    }
    // Route 2: proxy bare-invocation default.
    if basename == PROXY_INVOCATION_NAME {
        return vec!["proxy".to_string()];
    }
    // Route 3: bare invocation on a pipe starts the stdio MCP server.
    if stdin_is_pipe {
        return vec!["serve".to_string()];
    }
    Vec::new()
}

#[cfg(test)]
#[path = "resolve_argv0_dispatch_tests.rs"]
mod tests;
