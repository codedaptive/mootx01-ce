// codechi:test zit
//! Unit tests for `read_long_option`: the shared long-option syntax, through the parsers
//! that read it.

use crate::cli::cli_test_support::{p, strings};
use crate::cli::{BotLinkSub, Command, FactsCommand, ModelsCommand};

// Option syntax (R-218). A declared long option reads as ArgumentParser
// reads it: `--name=value` is the value after the first `=`; a separate token
// that starts with a dash is not a value; `--flag=x` is refused.

/// T1: `--name value` and `--name=value` give the same value.
#[test]
fn the_equals_form_and_the_separate_form_give_the_same_value() {
    assert_eq!(
        p(&["serve", "--db=work"]),
        Ok(Command::Serve { db: Some("work".into()), http: None, frozen: false, in_memory: false, mount: Vec::new() }),
        "serve --db=work must give the value serve --db work gives"
    );
    assert_eq!(
        p(&["serve", "--db=a=b"]),
        Ok(Command::Serve { db: Some("a=b".into()), http: None, frozen: false, in_memory: false, mount: Vec::new() }),
        "the value is everything after the first '='"
    );
}

/// T2: a separate value that starts with a dash is refused as a missing
/// value; the `=` form takes it.
#[test]
fn a_dash_leading_separate_value_is_refused_and_the_equals_form_takes_it() {
    let refused: [&[&str]; 3] = [&["serve", "--db", "-x"], &["serve", "--db", "-5"], &["serve", "--db", "--"]];
    for argv in refused {
        let got = p(argv);
        assert!(got.is_err(), "{argv:?} must be refused as a missing value, got {got:?}");
    }
    assert_eq!(
        p(&["serve", "--db=-x"]),
        Ok(Command::Serve { db: Some("-x".into()), http: None, frozen: false, in_memory: false, mount: Vec::new() })
    );
}

/// T3: `--name=` reads as the bare `--name`: it takes the next token as its
/// value, or is refused at the end of the line.
#[test]
fn an_empty_equals_reads_as_the_bare_option() {
    assert_eq!(
        p(&["serve", "--db=", "work"]),
        Ok(Command::Serve { db: Some("work".into()), http: None, frozen: false, in_memory: false, mount: Vec::new() }),
        "serve --db= work reads as serve --db work"
    );
    let at_end = p(&["serve", "--db="]);
    assert!(at_end.is_err(), "serve --db= at the end of the line must be refused, got {at_end:?}");
    let dash = p(&["serve", "--db=", "-x"]);
    assert!(dash.is_err(), "serve --db= -x must be refused, got {dash:?}");
}

/// T4: a separate empty token and a lone dash are values, as ArgumentParser
/// reads them.
#[test]
fn a_separate_empty_token_and_a_lone_dash_are_values() {
    assert_eq!(
        p(&["serve", "--db", ""]),
        Ok(Command::Serve { db: Some(String::new()), http: None, frozen: false, in_memory: false, mount: Vec::new() })
    );
    assert_eq!(
        p(&["serve", "--db", "-"]),
        Ok(Command::Serve { db: Some("-".into()), http: None, frozen: false, in_memory: false, mount: Vec::new() })
    );
}

/// T5: a flag takes no value. `--flag=` is the bare flag; an attached
/// non-empty value is a usage error.
#[test]
fn a_flag_refuses_an_attached_value() {
    assert_eq!(
        p(&["query", "v", "--json="]),
        Ok(Command::Query { verb: "v".into(), db: None, json: true, args: Vec::new() }),
        "query v --json= reads as the bare --json"
    );
    let json_value = p(&["query", "v", "--json=x"]);
    assert!(json_value.is_err(), "query v --json=x must be refused, got {json_value:?}");
    assert_eq!(
        p(&["serve", "--frozen="]),
        Ok(Command::Serve { db: None, http: None, frozen: true, in_memory: false, mount: Vec::new() }),
        "serve --frozen= reads as the bare --frozen"
    );
    let frozen_value = p(&["serve", "--frozen=x"]);
    assert!(frozen_value.is_err(), "serve --frozen=x must be refused, got {frozen_value:?}");
}

/// T7: the terminator stays in botlink's tail; facts floor refuses multiple values.
#[test]
fn everything_after_the_terminator_is_a_tail_token() {
    let refused_floors: [&[&str]; 2] = [
        &["facts", "floor", "--", "--db", "x"],
        &["facts", "floor", "--", "--db=x"],
    ];
    // FactsFloorCommand.swift:27 refuses the same lines because values.count > 1.
    for argv in refused_floors {
        assert!(p(argv).is_err(), "{argv:?}: facts floor refuses multiple values");
    }
    let floors: [(&[&str], &str); 2] = [
        (&["facts", "floor", "-0.5"], "-0.5"),
        (&["facts", "floor", "--"], "--"),
    ];
    for (argv, expected_value) in floors {
        assert_eq!(
            p(argv),
            Ok(Command::Facts(FactsCommand::Floor {
                value: Some(expected_value.to_string()),
                db: None,
            })),
            "{argv:?}: a single value stays verbatim"
        );
    }
    let calls: [(&[&str], &[&str], Option<&str>); 3] = [
        (&["botlink", "call", "v", "--", "--db", "x"], &["--", "--db", "x"], None),
        (&["botlink", "call", "v", "--", "--db=x"], &["--", "--db=x"], None),
        (&["botlink", "call", "v", "--db=w", "--", "--k", "v"], &["--", "--k", "v"], Some("w")),
    ];
    for (argv, expected_tail, expected_db) in calls {
        assert_eq!(
            p(argv),
            Ok(Command::BotLink {
                sub: BotLinkSub::Call { verb: "v".into(), args_json: None, kv: strings(expected_tail) },
                http: None,
                db: expected_db.map(str::to_string),
            }),
            "{argv:?}: the terminator itself stays in the tail"
        );
    }
}

/// T6: the `=` form is split before any positional arm, so the value is the
/// option's and no positional takes it.
#[test]
fn the_equals_form_is_split_before_a_positional() {
    assert_eq!(
        p(&["facts", "floor", "--db=x"]),
        Ok(Command::Facts(FactsCommand::Floor { value: None, db: Some("x".into()) }))
    );
    assert_eq!(
        p(&["recall-effort", "--db=x"]),
        Ok(Command::RecallEffort { value: None, db: Some("x".into()) })
    );
    assert_eq!(
        p(&["candidate-pick", "--db=x"]),
        Ok(Command::CandidatePick { value: None, db: Some("x".into()) })
    );
    assert_eq!(
        p(&["jev-judge", "--db=x"]),
        Ok(Command::JevJudge { judge: None, key_stdin: false, clear_key: false, allow_plaintext_key: false, db: Some("x".into()) })
    );
    assert_eq!(
        p(&["models", "install", "id", "--db=x"]),
        Ok(Command::Models(ModelsCommand::Install { id: Some("id".into()), manifest: None, db: Some("x".into()) }))
    );
}
