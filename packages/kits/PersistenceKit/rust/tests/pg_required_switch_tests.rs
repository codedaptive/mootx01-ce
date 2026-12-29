// codechi:test zit
//! Proves the decision every PersistenceKit live PostgreSQL test takes before it
//! touches a server (R-259 item 4, S-168): a non-empty URL always runs, whatever
//! the required flag says; without one, only the exact flag text "1" fails the
//! test, and every other flag value (absent, empty, "0", "true", padded, or
//! repeated) records a skip. The vectors match LocusKit's live-test rule
//! (`LocusKit/rust/tests/postgres_live_tests.rs`), so both kits switch alike.
//! The rule lives in `persistence_kit::pg_test_support` (feature
//! `pg-test-support`); `common` re-exports it. No PostgreSQL server is needed.

use crate::common::{required_switch_decision, RequiredSwitchDecision};

/// The public test-support export and the common re-export share the same rule and type.
#[test]
fn exported_switch_is_public_and_common_delegates_to_it() {
    use persistence_kit::pg_test_support::{
        required_switch_decision, RequiredSwitchDecision, PG_REQUIRED_ENV, PG_URL_ENV,
    };

    assert_eq!(PG_URL_ENV, "PERSISTENCEKIT_PG_URL");
    assert_eq!(PG_REQUIRED_ENV, "POSTGRES_TEST_REQUIRED");
    assert_eq!(
        required_switch_decision(Some("scratch-url"), Some("1")),
        RequiredSwitchDecision::Run("scratch-url".to_owned()),
    );
    assert_eq!(required_switch_decision(None, Some("1")), RequiredSwitchDecision::Fail);
    assert_eq!(required_switch_decision(Some(""), Some("true")), RequiredSwitchDecision::Skip);

    let decision: persistence_kit::pg_test_support::RequiredSwitchDecision =
        crate::common::required_switch_decision(None, None);
    assert_eq!(decision, RequiredSwitchDecision::Skip);

    let _pg_base_url: fn(&str) -> Option<String> = persistence_kit::pg_test_support::pg_base_url;
}

/// Covers URL precedence and exact-text required switching without PostgreSQL.
#[test]
fn required_switch_decision_vectors() {
    // Flag values that do not demand a server: only the exact text "1" does.
    let off_flags = [
        None,
        Some(""),
        Some("0"),
        Some("true"),
        Some("01"),
        Some(" 1"),
        Some("1 "),
        Some("yes"),
        Some("TRUE"),
        Some("11"),
    ];
    for flag in off_flags.into_iter().chain([Some("1")]) {
        assert_eq!(
            required_switch_decision(Some("scratch-url"), flag),
            RequiredSwitchDecision::Run("scratch-url".to_owned()),
            "a non-empty URL runs whatever the flag ({flag:?})",
        );
    }
    // An empty URL counts as no URL.
    for url in [None, Some("")] {
        assert_eq!(
            required_switch_decision(url, Some("1")),
            RequiredSwitchDecision::Fail,
            "no URL ({url:?}) with the required flag fails",
        );
        for flag in off_flags {
            assert_eq!(
                required_switch_decision(url, flag),
                RequiredSwitchDecision::Skip,
                "no URL ({url:?}) with flag {flag:?} skips",
            );
        }
    }
}
