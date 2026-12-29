// codechi:test rit
use super::{parse_arguments, Arguments};

/// Turn a slice of &str into the owned iterator `parse_arguments` takes.
fn parse(args: &[&str]) -> Result<Arguments, super::UsageError> {
    parse_arguments(args.iter().map(|s| (*s).to_string()))
}

#[test]
fn no_arguments_selects_the_active_estate() {
    let parsed = parse(&[]).expect("empty argv is valid");
    assert_eq!(parsed, Arguments { db: None, in_memory: false, help: false });
}

#[test]
fn db_takes_a_registered_name() {
    let parsed = parse(&["--db", "work"]).expect("a bare name is valid");
    assert_eq!(parsed.db.as_deref(), Some("work"));
    assert!(!parsed.in_memory);
}

#[test]
fn db_takes_a_directory_and_name() {
    let parsed = parse(&["--db", "/tmp/scratch/bench"]).expect("a pathname is valid");
    assert_eq!(parsed.db.as_deref(), Some("/tmp/scratch/bench"));
}

#[test]
fn in_memory_composes_with_db() {
    let parsed = parse(&["--db", "/tmp/scratch/bench", "--in-memory"])
        .expect("--db and --in-memory compose");
    assert_eq!(parsed.db.as_deref(), Some("/tmp/scratch/bench"));
    assert!(parsed.in_memory);
}

#[test]
fn help_is_accepted_in_both_spellings() {
    assert!(parse(&["--help"]).expect("--help is valid").help);
    assert!(parse(&["-h"]).expect("-h is valid").help);
}

#[test]
fn db_without_a_value_is_refused() {
    let error = parse(&["--db"]).expect_err("--db needs a value");
    assert!(error.0.contains("--db requires a value"), "{}", error.0);
}

#[test]
fn db_followed_by_a_flag_is_refused() {
    // A value beginning with "--" is refused so `--db --in-memory`
    // cannot silently become an estate named "--in-memory".
    let error = parse(&["--db", "--in-memory"]).expect_err("a flag is not an estate name");
    assert!(error.0.contains("requires an estate name"), "{}", error.0);
}

#[test]
fn repeated_db_is_refused() {
    let error = parse(&["--db", "a", "--db", "b"]).expect_err("two estates named");
    assert!(error.0.contains("--db given twice"), "{}", error.0);
}

#[test]
fn an_unknown_argument_is_refused() {
    let error = parse(&["--frozen"]).expect_err("aria-mcp takes no --frozen");
    assert!(error.0.contains("unexpected argument"), "{}", error.0);
}

/// ARIA_MCP_SERVER_INTERFACE §2.2, lines 90-91: help does not short-circuit.
/// Catches a `--help` arm that returns before checking the next argument.
#[test]
fn help_does_not_short_circuit_an_unknown_argument() {
    let error = parse(&["--help", "--bogus"]).expect_err("help does not skip an unknown argument");
    assert!(error.0.contains("unexpected argument"), "{}", error.0);
}

/// ARIA_MCP_SERVER_INTERFACE §2.2, lines 88-90: repetition is checked before the value.
/// Catches swapping the given-twice and missing-value checks.
#[test]
fn repeated_db_is_checked_before_the_missing_value() {
    let error = parse(&["--db", "a", "--db"]).expect_err("a repeated --db is refused first");
    assert!(error.0.contains("--db given twice"), "{}", error.0);
    assert!(!error.0.contains("requires a value"), "{}", error.0);
}

/// ARIA_MCP_SERVER_INTERFACE §2.1, line 72: `--in-memory` and `--db` compose in either order.
/// Catches `--in-memory` consuming the next argument or `--db` resetting `in_memory`.
#[test]
fn in_memory_composes_with_db_in_either_order() {
    let parsed = parse(&["--in-memory", "--db", "/tmp/scratch/bench"])
        .expect("--in-memory and --db compose");
    assert_eq!(parsed.db.as_deref(), Some("/tmp/scratch/bench"));
    assert!(parsed.in_memory);
}
