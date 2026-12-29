// codechi:test zit
//! Unit tests for `parse_botlink_call`.

use crate::cli::cli_test_support::p;
use crate::cli::{BotLinkSub, Command};

#[test]
fn botlink_call_help_returns_scoped_help_for() {
    // --help before the verb (first token position).
    assert_eq!(p(&["botlink", "call", "--help"]).unwrap(), Command::HelpFor("botlink call"));
    // --help after the verb (inside the kv loop).
    assert_eq!(p(&["botlink", "call", "my_verb", "--help"]).unwrap(), Command::HelpFor("botlink call"));
}

#[test]
fn botlink_call_parses_verb_and_kv() {
    let cmd = p(&["botlink", "call", "memory_search", "--limit", "5", "--query", "foo"]).unwrap();
    match cmd {
        Command::BotLink { sub: BotLinkSub::Call { verb, args_json, kv }, http, db } => {
            assert_eq!(verb, "memory_search");
            assert!(args_json.is_none());
            assert!(http.is_none());
            assert!(db.is_none());
            // --limit 5 --query foo collected in kv in order.
            assert_eq!(kv, vec!["--limit", "5", "--query", "foo"]);
        }
        other => panic!("expected BotLink Call, got {other:?}"),
    }
}

#[test]
fn botlink_call_with_args_flag() {
    let cmd = p(&["botlink", "call", "foo", "--args", r#"{"k":1}"#]).unwrap();
    match cmd {
        Command::BotLink { sub: BotLinkSub::Call { verb, args_json, kv }, .. } => {
            assert_eq!(verb, "foo");
            assert_eq!(args_json.as_deref(), Some(r#"{"k":1}"#));
            assert!(kv.is_empty());
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn botlink_call_missing_verb_is_usage_error() {
    assert!(p(&["botlink", "call"]).is_err());
}

#[test]
fn botlink_call_kv_tokens_captured_in_order() {
    // Unrecognized flags + positionals go into kv verbatim.
    let cmd = p(&["botlink", "call", "verb", "--z", "last", "--a", "first"]).unwrap();
    match cmd {
        Command::BotLink { sub: BotLinkSub::Call { kv, .. }, .. } => {
            assert_eq!(kv, vec!["--z", "last", "--a", "first"]);
        }
        other => panic!("{other:?}"),
    }
}
