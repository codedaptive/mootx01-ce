// codechi:test zit
//! A frozen serve never writes to the estate, on any transport. The resident
//! HTTP transport starts the Autonomic Governor and its duties, which write
//! the estate, so `aria_mcp::runtime::run` refuses to start when the posture
//! is frozen (`MOOTX01_FROZEN=1`) and `MOOTX01_HTTP_PORT` is set.
//!
//! These tests pin the refusal rule (`frozen_http_refused`) and its message
//! text. The test that drives the real entry point in a child process is in
//! the integration program (`tests/integration/frozen_http_refusal_tests.rs`).

use aria_mcp::estate_posture::EstatePosture;
use aria_mcp::runtime::{frozen_http_refusal_message, frozen_http_refused};

#[test]
fn refusal_requires_both_frozen_posture_and_http_port() {
    assert!(frozen_http_refused(EstatePosture::Frozen, "0"));
    assert!(frozen_http_refused(EstatePosture::Frozen, "7777"));
    assert!(!frozen_http_refused(EstatePosture::Frozen, ""));
    assert!(!frozen_http_refused(EstatePosture::Live, "7777"));
    assert!(!frozen_http_refused(EstatePosture::Live, ""));
}

#[test]
fn refusal_message_text_is_pinned() {
    assert_eq!(
        frozen_http_refusal_message("mootx01"),
        "mootx01 fatal: MOOTX01_FROZEN=1 cannot be combined with MOOTX01_HTTP_PORT \u{2014} the resident daemon runs background workers. Serve a frozen estate over stdio."
    );
}
