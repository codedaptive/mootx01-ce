// codechi:test zit
//! observer_tests.rs — tests for the resident observer enable decision.
//!
//! The bounded-window and gate force-tests live in the IntellectusLib Rust
//! conformance suite (§8 RecentWindowSink in
//! packages/libs/IntellectusLib/rust/tests/intellectus_lib_tests.rs): the
//! window primitive is shared, so its overflow/eviction/gate proofs belong
//! with the primitive. This suite proves the AriaResident-layer enable
//! decision: env opt-in OR store flag.
//!
//! `observer_should_enable` reads the process-global `ARIA_MCP_OBSERVER` env
//! var, so the env-sensitive cases run alone in a fresh child process before
//! setting and clearing the var. A writer-only lock cannot protect the parent
//! harness's child spawns: each child inherits ARIA_MCP_OBSERVER, and serve
//! children read it in run_mounted through observer_should_enable. The store-flag-only case is
//! asserted with the env var explicitly removed first.

use aria_mcp::runtime::observer_should_enable;

#[test]
fn store_flag_and_env_decision() {
    if crate::reexec::run_in_child() {
        return;
    }

    // Baseline: env var absent → decision follows the store flag only.
    std::env::remove_var("ARIA_MCP_OBSERVER");
    assert!(observer_should_enable(true), "store flag on must enable");
    assert!(!observer_should_enable(false), "both off must disable");

    // Truthy env values force enable even when the store flag is off.
    for truthy in ["1", "true", "TRUE", "yes", "On"] {
        std::env::set_var("ARIA_MCP_OBSERVER", truthy);
        assert!(
            observer_should_enable(false),
            "ARIA_MCP_OBSERVER={truthy} must enable on its own"
        );
    }

    // Falsey/garbage env values do not enable on their own.
    for falsey in ["0", "false", "no", "off", "", "banana"] {
        std::env::set_var("ARIA_MCP_OBSERVER", falsey);
        assert!(
            !observer_should_enable(false),
            "ARIA_MCP_OBSERVER={falsey} must not enable on its own"
        );
        // But the store flag still enables regardless of a falsey env var.
        assert!(
            observer_should_enable(true),
            "store flag on must enable even when ARIA_MCP_OBSERVER={falsey}"
        );
    }

    // Restore the child's default after all decision cases.
    std::env::remove_var("ARIA_MCP_OBSERVER");
}
