// codechi:test zit
//! Unit tests for `parse`: bare invocation, `--version`, unknown subcommands, and the subcommands
//! `parse` reads inline (`lock`, `hook-capture`).

use crate::cli::cli_test_support::p;
use crate::cli::Command;

#[test]
fn bare_invocation_on_terminal_is_help() {
    // Empty args reach parse only on a terminal; that prints usage, exit 0.
    assert_eq!(p(&[]).unwrap(), Command::Help);
}

#[test]
fn version_flag() {
    assert_eq!(p(&["--version"]).unwrap(), Command::Version);
}

#[test]
fn unknown_subcommand_is_usage_error() {
    assert!(p(&["frobnicate"]).is_err());
}

#[test]
fn lock_parses() {
    assert_eq!(p(&["lock"]).unwrap(), Command::Lock);
}

#[test]
fn lock_with_trailing_args_is_usage_error() {
    assert!(p(&["lock", "extra"]).is_err());
}

#[test]
fn hook_capture_parses() {
    assert_eq!(p(&["hook-capture"]).unwrap(), Command::HookCapture);
}

#[test]
fn hook_capture_with_trailing_args_is_usage_error() {
    assert!(p(&["hook-capture", "extra"]).is_err());
}
