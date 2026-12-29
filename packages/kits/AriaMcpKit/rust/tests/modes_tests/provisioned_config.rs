// codechi:test rit
//! Provisioned modes config from the estate's modes_config setting, dispatched (P).

use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};
use genius_locus_kit::coordinator::ModesManifest;

use super::support::{response_text, tools_call_response};

/// Build a `Dispatcher` with a provisioned `ModesManifest` applied to the default
/// estate BEFORE the dispatcher is constructed. This exercises the full wiring path:
/// `Dispatcher::tools_call` reads `provisioned_modes_config` on the first call
/// and applies it via `ModeSessionState::apply_preferences`.
fn make_provisioned_dispatcher(sticky_enabled: bool, coaching_calls: usize) -> Dispatcher {
    let registry = EstateRegistry::new_inmemory_bare();
    let config = ModesManifest { sticky_enabled, coaching_calls };
    registry
        .coord
        .lock()
        .expect("coordinator lock")
        .provision_modes_config(&registry.default.handle, &config, 0)
        .expect("provision_modes_config must succeed on in-memory estate");
    Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None)
}

// MARK: - P. Provisioned modes config (estate modes_config setting → dispatcher)

/// Gate: provisioned `sticky_enabled=false` → a mode declaration is accepted
/// and a response is returned (fail-open), but `sticky_recall_answer_mode` stays
/// None because the sticky code path is bypassed.
///
/// How it fails: if `sticky_enabled` is true (the default),
/// the Recall=Auto declaration would be sticky-stored and
/// `sticky_recall_answer_mode()` would return `Some("auto")`, failing the assertion.
#[test]
fn provisioned_sticky_disabled_declaration_not_sticky() {
    let dispatcher = make_provisioned_dispatcher(false, 25);

    // The first tool call triggers apply_preferences (sticky_enabled=false).
    // Declare Recall=Auto — declaration must be accepted (fail-open) but NOT sticky.
    let response = tools_call_response(
        &dispatcher,
        "moot_estate_status",
        serde_json::json!({ "mode": "Recall=Auto" }),
    );
    // Response must not be an error (fail-open).
    assert!(
        !response["result"]["isError"].as_bool().unwrap_or(false),
        "Response must not be an error when sticky is disabled; got: {:?}", response
    );

    // Sticky state must remain None because sticky_enabled=false.
    assert_eq!(
        dispatcher.sticky_recall_answer_mode_for_test(),
        None,
        "Sticky state must stay None when provisioned sticky_enabled=false (P1)"
    );
}

/// Gate: provisioned `coaching_calls=0` → coaching never fires across 30
/// calls. `should_coach()` must return false on every call.
///
/// How it fails: if the default `coaching_calls_x=25` is used instead, `should_coach()` fires at call 25 and the assertion fails.
// slow: 30 estate-status calls cross the default 25-call coaching cadence with coaching disabled (8.430 s solo).
#[test]
fn provisioned_coaching_calls_zero_never_coaches() {
    let dispatcher = make_provisioned_dispatcher(true, 0);

    // 30 calls through the dispatcher — coaching must never fire.
    for _ in 0..30 {
        let response = tools_call_response(
            &dispatcher,
            "moot_estate_status",
            serde_json::json!({}),
        );
        let text = response_text(&response);
        // The coaching block header is "[Moot coaching · call N]" — assert it is absent.
        assert!(
            !text.contains("[Moot coaching"),
            "Coaching block must not appear when coaching_calls=0 (P2); \
             got coaching block at some call. wire text:\n{text}"
        );
    }
}

/// Gate: provisioned `coaching_calls=2` → coaching ABSENT at call 1,
/// PRESENT at call 2.
///
/// This is the discriminating test: if the default 25 is used instead of the
/// provisioned value 2, coaching does NOT fire at call 2
/// and the assertion on call 2 fails.
#[test]
fn provisioned_coaching_calls_two_fires_on_call_two() {
    let dispatcher = make_provisioned_dispatcher(true, 2);

    // Call 1 — coaching must NOT fire (total = 1, not a multiple of 2).
    let response1 = tools_call_response(
        &dispatcher,
        "moot_estate_status",
        serde_json::json!({}),
    );
    let text1 = response_text(&response1);
    assert!(
        !text1.contains("[Moot coaching"),
        "Coaching must NOT fire on call 1 when coaching_calls=2 (P3 call 1); \
         wire text:\n{text1}"
    );

    // Call 2 — coaching MUST fire (total = 2, multiple of 2).
    // The coaching block header is "[Moot coaching · call N]".
    let response2 = tools_call_response(
        &dispatcher,
        "moot_estate_status",
        serde_json::json!({}),
    );
    let text2 = response_text(&response2);
    assert!(
        text2.contains("[Moot coaching"),
        "Coaching MUST fire on call 2 when coaching_calls=2 (P3 call 2 — \
         discriminating gate: fails if hardcoded constant 25 is still active); \
         wire text:\n{text2}"
    );
}
