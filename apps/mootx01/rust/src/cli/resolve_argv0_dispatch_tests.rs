// codechi:test zit
//! Unit tests for `resolve_argv0_dispatch`: the argv0 basename and bare-pipe routes.

use crate::cli::cli_test_support::{dispatch, dispatch_stdin, strings};
use crate::cli::{parse, Command};

// MARK: - resolve_argv0_dispatch

#[test]
fn bare_invocation_on_pipe_runs_serve() {
    assert_eq!(dispatch_stdin("mootx01", &[], true), strings(&["serve"]));
    assert_eq!(dispatch_stdin("/usr/local/bin/mootx01", &[], true), strings(&["serve"]));
    assert_eq!(parse(&dispatch_stdin("mootx01", &[], true)).unwrap(),
        Command::Serve { db: None, http: None, frozen: false, in_memory: false, mount: Vec::new() });
}

#[test]
fn bare_invocation_on_terminal_dispatches_to_help() {
    assert_eq!(dispatch_stdin("mootx01", &[], false), Vec::<String>::new());
    assert_eq!(parse(&dispatch_stdin("mootx01", &[], false)).unwrap(), Command::Help);
}

#[test]
fn explicit_args_on_pipe_are_untouched() {
    assert_eq!(dispatch_stdin("mootx01", &["status"], true), strings(&["status"]));
    assert_eq!(dispatch_stdin("mootx01", &["--help"], true), strings(&["--help"]));
}

#[test]
fn proxy_basename_on_pipe_wins_over_serve() {
    assert_eq!(dispatch_stdin("mootx01-proxy", &[], true), strings(&["proxy"]));
}

#[test]
fn botlink_basename_on_pipe_wins_over_serve() {
    assert_eq!(dispatch_stdin("mootx01-botLink", &[], true), strings(&["botlink"]));
    assert_eq!(dispatch_stdin("mootx01-botLink", &["ping"], true), strings(&["botlink", "ping"]));
}

#[test]
fn argv0_proxy_basename_with_no_args_injects_proxy() {
    assert_eq!(dispatch("/usr/local/bin/mootx01-proxy", &[]), vec!["proxy".to_string()]);
    assert_eq!(dispatch("mootx01-proxy", &[]), vec!["proxy".to_string()]);
    // Windows-style separator.
    assert_eq!(dispatch(r"C:\Users\dev\mootx01-proxy.exe", &[]), Vec::<String>::new(),
        "a .exe suffix does not match the exact basename — documents the current exact-match behavior");
}

#[test]
fn argv0_proxy_basename_with_explicit_args_untouched() {
    assert_eq!(dispatch("mootx01-proxy", &["install", "--yes"]), vec!["install".to_string(), "--yes".to_string()]);
}

#[test]
fn only_exact_basename_triggers_dispatch() {
    assert_eq!(dispatch("mootx01-proxy-dev", &[]), Vec::<String>::new());
    assert_eq!(dispatch("not-mootx01-proxy", &[]), Vec::<String>::new());
}

// MARK: - resolve_argv0_dispatch botLink routes

#[test]
fn argv0_botlink_bare_injects_botlink() {
    // (mootx01-botLink, []) -> ["botlink"]
    assert_eq!(
        dispatch("mootx01-botLink", &[]),
        vec!["botlink".to_string()]
    );
}

#[test]
fn argv0_botlink_with_ping_prepends() {
    // (mootx01-botLink, ["ping"]) -> ["botlink", "ping"]
    assert_eq!(
        dispatch("mootx01-botLink", &["ping"]),
        vec!["botlink".to_string(), "ping".to_string()]
    );
}

#[test]
fn argv0_botlink_no_double_prepend() {
    // (mootx01-botLink, ["botlink", "ping"]) -> unchanged
    assert_eq!(
        dispatch("mootx01-botLink", &["botlink", "ping"]),
        vec!["botlink".to_string(), "ping".to_string()]
    );
}

#[test]
fn argv0_botlink_help_flag_prepended() {
    // (mootx01-botLink, ["--help"]) -> ["botlink", "--help"]
    assert_eq!(
        dispatch("mootx01-botLink", &["--help"]),
        vec!["botlink".to_string(), "--help".to_string()]
    );
}

#[test]
fn argv0_botlink_absolute_path_prepends() {
    // (/abs/path/mootx01-botLink, ["ping"]) -> ["botlink", "ping"]
    assert_eq!(
        dispatch("/usr/local/bin/mootx01-botLink", &["ping"]),
        vec!["botlink".to_string(), "ping".to_string()]
    );
}
