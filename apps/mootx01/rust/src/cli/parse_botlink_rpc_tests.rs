// codechi:test zit
//! Unit tests for `parse_botlink_rpc`.

use crate::cli::cli_test_support::p;
use crate::cli::{BotLinkSub, Command};

#[test]
fn botlink_rpc_help_returns_scoped_help_for() {
    assert_eq!(p(&["botlink", "rpc", "--help"]).unwrap(), Command::HelpFor("botlink rpc"));
}

#[test]
fn botlink_rpc_no_frame_parses() {
    assert_eq!(
        p(&["botlink", "rpc"]).unwrap(),
        Command::BotLink { sub: BotLinkSub::Rpc { frame: None }, http: None, db: None }
    );
}

#[test]
fn botlink_rpc_with_frame() {
    let cmd = p(&["botlink", "rpc", r#"{"jsonrpc":"2.0","id":1,"method":"x","params":{}}"#]).unwrap();
    match cmd {
        Command::BotLink { sub: BotLinkSub::Rpc { frame: Some(f) }, .. } => {
            assert!(f.contains("jsonrpc"));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn botlink_rpc_two_positionals_is_usage_error() {
    assert!(p(&["botlink", "rpc", "frame1", "frame2"]).is_err());
}

#[test]
fn botlink_rpc_unknown_flag_is_usage_error() {
    assert!(p(&["botlink", "rpc", "--bogus"]).is_err());
}
