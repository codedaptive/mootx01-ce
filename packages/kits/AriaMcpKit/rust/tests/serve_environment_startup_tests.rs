// codechi:test zit
//! The serve's frozen-posture reader at startup (`MOOTX01_FROZEN`).
//!
//! The posture test sets `MOOTX01_FROZEN` in the process environment, so it
//! runs in a fresh child (`crate::reexec`); `EstatePosture::from_process_environment`
//! is the reader. The HTTP port reader's test is in the integration program
//! (`tests/integration/serve_environment_startup_tests.rs`).

use aria_mcp::estate_posture::EstatePosture;

/// The value "1" freezes: "0" and the empty value read from the
/// process environment stay live. The "1" control shows the reader reads the
/// variable at all.
#[test]
fn frozen_env_zero_and_empty_are_not_frozen() {
    if crate::reexec::run_in_child() {
        return;
    }
    for (value, expected) in [("1", EstatePosture::Frozen), ("0", EstatePosture::Live), ("", EstatePosture::Live)] {
        std::env::set_var(EstatePosture::ENVIRONMENT_KEY, value);
        assert_eq!(EstatePosture::from_process_environment(), expected, "MOOTX01_FROZEN={value:?}");
    }
}
