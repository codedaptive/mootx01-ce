// codechi:test zut
//! The required-switch decision vectors, without PostgreSQL.

use super::support::{RequiredSwitchDecision, required_switch_decision};

/// Covers URL precedence and exact-text required switching without PostgreSQL.
#[test]
fn required_switch_decision_vectors() {
    let off_flags = [
        None, Some(""), Some("0"), Some("true"), Some("01"), Some(" 1"),
        Some("1 "), Some("yes"), Some("TRUE"), Some("11"),
    ];
    for flag in off_flags.into_iter().chain([Some("1")]) {
        assert_eq!(
            required_switch_decision(Some("scratch-url"), flag),
            RequiredSwitchDecision::Run("scratch-url".to_owned()),
        );
    }
    for url in [None, Some("")] {
        assert_eq!(required_switch_decision(url, Some("1")), RequiredSwitchDecision::Fail);
        for flag in off_flags {
            assert_eq!(required_switch_decision(url, flag), RequiredSwitchDecision::Skip);
        }
    }
}
