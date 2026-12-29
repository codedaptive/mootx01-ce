// codechi:test zit
//! Unit tests for `parse_query`.

use crate::cli::cli_test_support::p;
use crate::cli::Command;

#[test]
fn query_verb_and_passthrough() {
    assert_eq!(
        p(&["query", "drawer_recall", "--db", "work", "--json", "--limit", "5"]).unwrap(),
        Command::Query {
            verb: "drawer_recall".into(),
            db: Some("work".into()),
            json: true,
            args: vec!["--limit".into(), "5".into()],
        }
    );
}
