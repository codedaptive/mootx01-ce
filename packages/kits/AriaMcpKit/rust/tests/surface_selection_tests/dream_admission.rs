// codechi:test zit
//! `moot_dream` admission: the 24-hour ceiling on `now` and the per-call session
//! id.

use std::sync::Arc;

use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};

use crate::dispatch_support::{v2_dispatcher, MonitoringProbe};

use super::contradictions_support::call;
use super::support::iso8601_utc;

/// Wall-clock helper for the dream ceiling tests.
///
/// The dispatcher stamps each call with `bench_clock_now()`, which is the wall
/// clock unless `MOOT_BENCH_EPOCH_NOW` pins it. These tests avoid touching that
/// env seam (it is cached process-wide and other tests share the process) and
/// instead choose offsets that hold under either mode: a value 48 hours ahead of
/// the wall clock is beyond the 24-hour ceiling whether the authority clock is
/// the wall clock or a pinned past instant, and a value in the past is inside
/// the ceiling under both, because the ceiling is an upper bound only.
fn wall_clock_millis() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock after epoch")
        .as_millis() as i64
}

/// The 24-hour ceiling on `moot_dream`'s `now` is enforced by
/// `SelectedDreamAuthority::admit`, and a breach must surface as -32602 rather
/// than an operational refusal envelope. The distinction matters because the
/// cycle prunes recall traces at the stamped instant minus thirty days, so an
/// out-of-range clock would delete every trace in the estate.
#[test]
fn v2_dream_far_future_now_is_refused_as_invalid_argument() {
    let dispatcher = v2_dispatcher(Arc::new(MonitoringProbe::enabled()));
    let far_future = iso8601_utc(wall_clock_millis() + 48 * 3_600 * 1_000);
    let response = call(&dispatcher, "moot_dream", serde_json::json!({ "now": far_future }));

    assert!(
        response.get("error").is_some(),
        "a far-future now must raise a JSON-RPC error, got {response}"
    );
    assert_eq!(
        response["error"]["code"], -32602,
        "the ceiling breach must be invalid-params, not an operational refusal: {response}"
    );
    assert_eq!(
        response["error"]["data"]["path"], "$.now",
        "the error must name the offending argument: {response}"
    );
    assert!(
        response.as_object().expect("response must be an object").get("result").is_none(),
        "a refused call must not also produce a result envelope: {response}"
    );
}

/// Every `moot_dream` admission mints its own session id in
/// production. Two dreams through the dispatcher leave two `dreamStart`
/// markers whose `session=<id>` reasons carry distinct lowercase 8-4-4-4-12
/// hex ids, so the id comes from `SelectedDreamAuthority::admit` per call and
/// not from a fixed value.
#[test]
fn production_dream_mints_distinct_lowercase_ids() {
    let registry = EstateRegistry::new_inmemory();
    let coord = Arc::clone(&registry.default.coord);
    let handle = registry.default.handle.clone();
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);

    for _ in 0..2 {
        let response = call(&dispatcher, "moot_dream", serde_json::json!({}));
        assert_eq!(response["result"]["isError"], false, "each dream must complete: {response}");
    }

    let ids: Vec<String> = {
        let coord = coord.lock().expect("coordinator lock");
        coord
            .audit_events(&handle, None, 1_000)
            .expect("audit_events read")
            .iter()
            .filter(|event| event.verb == "dreamStart")
            .map(|event| {
                let reason = event.reason.clone().unwrap_or_default();
                reason.strip_prefix("session=").unwrap_or_else(|| panic!("dreamStart reason must be session=<id>, got {reason:?}")).to_owned()
            })
            .collect()
    };
    assert_eq!(ids.len(), 2, "two dreams must leave two dreamStart markers: {ids:?}");
    for id in &ids {
        let bytes = id.as_bytes();
        let well_formed = bytes.len() == 36
            && bytes.iter().enumerate().all(|(index, byte)| match index {
                8 | 13 | 18 | 23 => *byte == b'-',
                _ => byte.is_ascii_digit() || (b'a'..=b'f').contains(byte),
            });
        assert!(well_formed, "session id must be lowercase 8-4-4-4-12 hex: {id:?}");
    }
    assert_ne!(ids[0], ids[1], "each admission must mint a fresh session id: {ids:?}");
}

/// A caller instant inside the ceiling is admitted and the cycle runs. A past
/// instant is always inside the ceiling, which keeps the assertion independent
/// of whichever clock the authority is using.
#[test]
fn v2_dream_past_now_is_admitted_and_the_cycle_runs() {
    let dispatcher = v2_dispatcher(Arc::new(MonitoringProbe::enabled()));
    let past = iso8601_utc(wall_clock_millis() - 3_600 * 1_000);
    let response = call(&dispatcher, "moot_dream", serde_json::json!({ "now": past }));

    assert!(
        response.get("error").is_none(),
        "an in-range now must not raise a transport error: {response}"
    );
    assert_eq!(
        response["result"]["isError"], false,
        "an in-range now must complete: {response}"
    );
}
