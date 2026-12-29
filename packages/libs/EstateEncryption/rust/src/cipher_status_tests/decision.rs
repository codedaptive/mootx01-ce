// codechi:test zut
//! V1 to V3: the pure decision and the message.

use crate::*;
use super::support::*;

/// The exact pinned `cipherInactive` message for the schema `main` (SPEC § 5.0). Both ports write this text.
const MAIN_MESSAGE: &str = "the cipher is not active on schema main after keying: PRAGMA cipher_status did not return 1, so a write would be plaintext; the open was refused before any write";

// ─────────────────────────────────────────────────────────────────────────────
// V1 to V3: the pure decision and the message
// ─────────────────────────────────────────────────────────────────────────────

/// V1: the text `1` is the only status that passes.
#[test]
fn the_status_one_text_passes() {
    assert_eq!(check_cipher_status(Some("1"), "main"), Ok(()));
}

/// V2: every other status refuses with `CipherInactive` for the schema given. No row or a
/// NULL is `None`. A near miss (`" 1"`, `"01"`, `"true"`) is not `1`. Every case runs, so
/// one run reports every failure.
#[test]
fn any_status_other_than_the_exact_text_one_is_refused() {
    let cases: [(&str, Option<&str>); 6] = [
        ("\"0\"", Some("0")),
        ("none (no row or NULL)", None),
        ("empty", Some("")),
        ("\" 1\"", Some(" 1")),
        ("\"01\"", Some("01")),
        ("\"true\"", Some("true")),
    ];
    let mut failures: Vec<String> = Vec::new();
    for (label, status) in cases {
        let got = check_cipher_status(status, "main");
        let expected: MigrationResult<()> = Err(inactive("main"));
        if got != expected {
            failures.push(format!("status {label}: expected {expected:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// V3: the `Display` text of `CipherInactive` for `main` equals the pinned SPEC § 5.0 text exactly.
#[test]
fn the_cipher_inactive_message_is_the_contract_text() {
    assert_eq!(inactive("main").to_string(), MAIN_MESSAGE);
}

/// V3, schema escape: the schema name passes through `escaped_for_display` in the
/// message, so a control character in it cannot break the line. The refusal still holds
/// the schema as given. Not a separate vector in the contract; SPEC § 6 and § 7.1 state the escape.
#[test]
fn the_message_escapes_the_schema_name() {
    let refusal = inactive("ma\nin");
    assert_eq!(
        refusal.to_string(),
        "the cipher is not active on schema ma\\u{000A}in after keying: PRAGMA cipher_status did not return 1, so a write would be plaintext; the open was refused before any write"
    );
    assert_eq!(check_cipher_status(Some("0"), "ma\nin"), Err(refusal));
}
