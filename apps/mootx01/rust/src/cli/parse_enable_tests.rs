// codechi:test zit
//! Unit tests for `parse_enable`.

use crate::cli::cli_test_support::p;
use crate::cli::Command;

#[test]
fn enable_harness_memory_parses() {
    assert_eq!(
        p(&["enable", "harness-memory"]).unwrap(),
        Command::Enable { feature: "harness-memory".into(), yes: false, ingest_all: false }
    );
}

#[test]
fn enable_harness_memory_with_flags() {
    assert_eq!(
        p(&["enable", "harness-memory", "--yes", "--ingest-all"]).unwrap(),
        Command::Enable { feature: "harness-memory".into(), yes: true, ingest_all: true }
    );
}

#[test]
fn enable_memory_tool_parses() {
    assert_eq!(
        p(&["enable", "memory-tool"]).unwrap(),
        Command::Enable { feature: "memory-tool".into(), yes: false, ingest_all: false }
    );
}

#[test]
fn enable_without_feature_is_usage_error() {
    assert!(p(&["enable"]).is_err());
}
