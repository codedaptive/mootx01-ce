// codechi:test zit
//! Unit tests for `parse_preference`.

use crate::cli::cli_test_support::p;
use crate::cli::{unexpected, Command, PreferenceCommand, UsageError};

/// A supported preference key follows an attached estate selector.
#[test]
fn preference_get_reads_attached_db_before_key() {
    assert_eq!(
        p(&["preference", "get", "--db=work", "fact_extractor"]),
        Ok(Command::Preference(PreferenceCommand::Get { key: "fact_extractor".into(), db: Some("work".into()) }))
    );
}

/// A separate db value is consumed before filling the required key.
#[test]
fn preference_get_reads_separate_db_before_key() {
    assert_eq!(
        p(&["preference", "get", "--db", "work", "fact_extractor"]),
        Ok(Command::Preference(PreferenceCommand::Get { key: "fact_extractor".into(), db: Some("work".into()) }))
    );
}

/// Declared options may precede or separate the ordered key and value.
#[test]
fn preference_set_reads_db_before_positionals() {
    let arguments: [&[&str]; 4] = [
        &["preference", "set", "--db=work", "fact_extractor", "apple"],
        &["preference", "set", "--db", "work", "fact_extractor", "apple"],
        &["preference", "set", "fact_extractor", "--db=work", "apple"],
        &["preference", "set", "fact_extractor", "--db", "work", "apple"],
    ];
    let expected = Ok(Command::Preference(PreferenceCommand::Set {
        key: "fact_extractor".into(), value: "apple".into(), db: Some("work".into()),
    }));
    assert_eq!(arguments.map(p), [expected.clone(), expected.clone(), expected.clone(), expected]);
}

/// A terminator cannot supply a missing key or value; diagnostics stay unchanged.
#[test]
fn preference_terminator_does_not_supply_a_missing_positional() {
    assert_eq!(
        [p(&["preference", "get", "--"]), p(&["preference", "set", "fact_extractor", "--"])],
        [
            Err(UsageError("Error: 'preference get <key>' requires a value.".into())),
            Err(UsageError("Error: 'preference set <key> <on|off>' requires a value.".into())),
        ]
    );
}

/// After the terminator, option-shaped tokens, a lone dash and empty tokens stay positional.
#[test]
fn preference_terminator_leaves_later_tokens_positional() {
    let mut got = Vec::new();
    let mut expected = Vec::new();
    for key in ["fact_extractor", "--db=work", "--help", "-", ""] {
        got.push(p(&["preference", "get", "--", key]));
        expected.push(Ok(Command::Preference(PreferenceCommand::Get { key: key.into(), db: None })));
    }
    for argv in [
        &["preference", "set", "--", "fact_extractor", "apple"][..],
        &["preference", "set", "fact_extractor", "--", "apple"][..],
    ] {
        got.push(p(argv));
        expected.push(Ok(Command::Preference(PreferenceCommand::Set {
            key: "fact_extractor".into(), value: "apple".into(), db: None,
        })));
    }
    got.push(p(&["preference", "set", "fact_extractor", "--", "--help"]));
    expected.push(Ok(Command::Preference(PreferenceCommand::Set {
        key: "fact_extractor".into(), value: "--help".into(), db: None,
    })));
    assert_eq!(got, expected);
}

/// Help is recognised between positionals and after an estate option, before `--`.
#[test]
fn preference_help_is_recognised_between_positionals() {
    let mut got = Vec::new();
    for help in ["--help", "-h"] {
        got.push(p(&["preference", "get", "--db", "work", help]));
        got.push(p(&["preference", "set", "fact_extractor", help]));
        got.push(p(&["preference", "set", "--db", "work", help]));
    }
    assert_eq!(got, vec![Ok(Command::HelpFor("preference")); 6]);
}

/// Unknown dash-leading tokens are usage errors rather than keys or values.
#[test]
fn preference_unknown_options_are_not_positionals() {
    assert_eq!(
        [
            p(&["preference", "get", "--unknown"]),
            p(&["preference", "get", "-x"]),
            p(&["preference", "set", "--unknown", "apple"]),
            p(&["preference", "set", "fact_extractor", "--unknown"]),
        ],
        [
            Err(unexpected("--unknown", "preference get")),
            Err(unexpected("-x", "preference get")),
            Err(unexpected("--unknown", "preference set")),
            Err(unexpected("--unknown", "preference set")),
        ]
    );
}

/// Before a key, db keeps the shared attached, empty and dash-value rules.
#[test]
fn preference_option_values_follow_r218_before_positionals() {
    let mut got = Vec::new();
    let mut expected = Vec::new();
    for (argv, db) in [
        (&["preference", "get", "--db=", "work", "fact_extractor"][..], "work"),
        (&["preference", "get", "--db=-x", "fact_extractor"][..], "-x"),
        (&["preference", "get", "--db", "", "fact_extractor"][..], ""),
        (&["preference", "get", "--db", "-", "fact_extractor"][..], "-"),
    ] {
        got.push(p(argv));
        expected.push(Ok(Command::Preference(PreferenceCommand::Get { key: "fact_extractor".into(), db: Some(db.into()) })));
    }
    for argv in [
        &["preference", "get", "--db"][..],
        &["preference", "get", "--db="][..],
        &["preference", "get", "--db", "-x"][..],
        &["preference", "get", "--db=", "--"][..],
    ] {
        got.push(p(argv));
        expected.push(Err(UsageError("Error: '--db' requires a value.".into())));
    }
    assert_eq!(got, expected);
}
