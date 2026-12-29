// codechi:test zit
//! commands/jev_judge/tests.rs — tests of the jev-judge command.

use super::run::{output, read_key_line};
use support::FIXTURE_KEY;

mod support;

#[test]
fn the_flag_reaches_the_command() {
    let args: Vec<String> = ["jev-judge", "on", "--key-stdin", "--allow-plaintext-key"]
        .iter().map(|a| a.to_string()).collect();
    let parsed = crate::cli::parse(&args);
    assert!(matches!(parsed, Ok(crate::cli::Command::JevJudge { allow_plaintext_key: true, key_stdin: true, .. })),
        "{parsed:?}");
}

#[test]
fn refusals_come_before_the_estate_is_opened_and_never_show_the_key() {
    // An estate name that cannot resolve: a refusal before the open never reaches it.
    let db = Some("/nonexistent-dir-for-jev-judge-test/estate");
    let mut blank = || read_key_line(&mut "  \n".as_bytes());
    assert_eq!(output(Some("maybe"), false, false, false, db, &mut blank).unwrap_err(),
        "fact_judge_jev.switch must be on or off");
    assert_eq!(output(None, true, true, false, db, &mut blank).unwrap_err(), "set a Jev key or clear it, not both");
    assert_eq!(output(None, true, false, false, db, &mut blank).unwrap_err(), "the Jev key is empty");
    assert_eq!(read_key_line(&mut "fixture-key-0001\r\n".as_bytes()).unwrap(), FIXTURE_KEY);
}
