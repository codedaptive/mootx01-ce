// codechi:test rit
//! `moot_dream` association sweep: the `associates` modes and the admitted
//! instant on written associations.

use std::sync::Arc;

use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};

use crate::dispatch_support::{v2_dispatcher, MonitoringProbe};

use super::contradictions_support::call;
use super::support::iso8601_utc;

/// `associates: "off"` skips the association sweep entirely, so the receipt
/// carries neither association field. The default cadence runs the sweep, so it
/// carries both. Asserting on the presence of the fields proves the mode
/// reached the lower, which a no-error assertion would not.
#[test]
fn v2_dream_associates_off_skips_the_sweep_and_default_runs_it() {
    let dispatcher = v2_dispatcher(Arc::new(MonitoringProbe::enabled()));

    let off = call(&dispatcher, "moot_dream", serde_json::json!({ "associates": "off" }));
    assert_eq!(off["result"]["isError"], false, "associates:off must complete: {off}");
    let off_data = &off["result"]["structuredContent"]["data"];
    assert!(
        off_data.get("associationsWritten").is_none(),
        "associates:off must skip the sweep, so associationsWritten is absent: {off_data}"
    );
    assert!(
        off_data.get("associationsNonUniqueProbes").is_none(),
        "associates:off must skip the sweep, so associationsNonUniqueProbes is absent: {off_data}"
    );

    let default = call(&dispatcher, "moot_dream", serde_json::json!({}));
    assert_eq!(default["result"]["isError"], false, "default must complete: {default}");
    let default_data = &default["result"]["structuredContent"]["data"];
    assert!(
        default_data.get("associationsWritten").is_some(),
        "the default cadence must run the sweep: {default_data}"
    );
}

/// `associates: "all"` runs the sweep with the full-estate probe bound rather
/// than the default cadence. The receipt does not expose the limit, and the
/// limit reaches `associate_sweep` through a concrete coordinator with no seam
/// to intercept it, so the exact value passed is NOT asserted here. What is
/// asserted is that the mode reached the lower and ran the sweep. On an empty
/// estate a 50-probe and a 10_000-probe sweep produce identical receipts, so no
/// receipt assertion could distinguish them; the two constants the branch
/// selects between are crate-private and are pinned by
/// `associates_mode_selects_the_documented_probe_bounds` in `v2::dream`.
#[test]
fn v2_dream_associates_all_runs_the_sweep_against_the_full_estate_bound() {
    let dispatcher = v2_dispatcher(Arc::new(MonitoringProbe::enabled()));
    let all = call(&dispatcher, "moot_dream", serde_json::json!({ "associates": "all" }));
    assert_eq!(all["result"]["isError"], false, "associates:all must complete: {all}");
    assert!(
        all["result"]["structuredContent"]["data"].get("associationsWritten").is_some(),
        "associates:all must run the sweep: {all}"
    );

}

/// `associates: "all"` probes all items in the estate; the default cadence
/// probes only the 50 most recent.  With a two-cluster estate — cluster B
/// (older, 8 items) and cluster A (newer, 52 items) — default mode cannot
/// reach cluster B because the 50-probe recency window is exhausted by cluster
/// A alone. All-mode probes all 60 and adds associations to the settled estate,
/// so the total `allWritten > defaultWritten`.
///
/// Mutation gate: with the default 50-probe limit, the second pass finds only
/// settled pairs and cannot increase the count.
// slow: 8+52 live filings cross the fixed 50-probe recency cap before two dream passes (17.866 s solo).
#[test]
fn v2_dream_all_mode_reaches_older_items_that_default_mode_skips() {
    // Default mode runs first with the 50-probe cadence.
    let registry_default = EstateRegistry::new_inmemory();
    let coord_default = Arc::clone(&registry_default.coord);
    let handle_default = registry_default.default.handle.clone();
    let dispatcher_default = Dispatcher::new(
        registry_default,
        "ARIA_MCP_Rust", "test", "test-serial", Some(Arc::new(MonitoringProbe::enabled())),
    );

    // Plant cluster B first (older — planted before cluster A so filed_at is
    // strictly earlier and falls outside the 50-probe recency window).
    for i in 1..=8_i32 {
        let r = call(
            &dispatcher_default,
            "moot_file_memory",
            serde_json::json!({
                "content": format!("quantum error qubit alignment {i} correction"),
                "subject": format!("quantum error qubit alignment {i} correction"),
                "location": "test/cluster-b",
                "impatient": true
            }),
        );
        assert!(r.get("error").is_none(), "cluster-B plant {i} must not error: {r}");
    }

    // Plant cluster A (newer — 52 items, fills and exceeds the 50-probe window).
    for i in 1..=52_i32 {
        let r = call(
            &dispatcher_default,
            "moot_file_memory",
            serde_json::json!({
                "content": format!("api timeout endpoint {i} seconds response time"),
                "subject": format!("api timeout endpoint {i} seconds response time"),
                "location": "test/cluster-a",
                "impatient": true
            }),
        );
        assert!(r.get("error").is_none(), "cluster-A plant {i} must not error: {r}");
    }

    let default_result = call(&dispatcher_default, "moot_dream", serde_json::json!({}));
    assert_eq!(
        default_result["result"]["isError"], false,
        "default dream must complete: {default_result}"
    );
    let default_written = coord_default
        .lock()
        .unwrap()
        .recall_associations(&handle_default)
        .expect("recall default associations")
        .len();

    // Reuse the settled estate: only associations missed by the default
    // window can increase the count in the all-mode pass.
    let all_result = call(
        &dispatcher_default,
        "moot_dream",
        serde_json::json!({ "associates": "all" }),
    );
    assert_eq!(
        all_result["result"]["isError"], false,
        "all-mode dream must complete: {all_result}"
    );
    let all_written = coord_default
        .lock()
        .unwrap()
        .recall_associations(&handle_default)
        .expect("recall all-mode associations")
        .len();

    assert!(
        all_written > default_written,
        "all-mode must write more associations than default ({all_written} > {default_written}): \
         all-mode probes all 60 items including the older cluster-B items that the \
         50-probe default window cannot reach"
    );
}

/// A past `now` within the admission ceiling must be accepted AND used to stamp
/// associations written during the dream cycle.  This verifies that
/// `SelectedDreamAuthority::admit` forwards the proposed instant to the
/// estate's association sweep rather than substituting the wall clock.
///
/// Setup: a wired in-memory estate with three similar items planted via
/// `moot_file_memory impatient:true` (so the VectorStore is populated
/// synchronously).  The dream runs with `now = "2021-01-01T00:00:00Z"`
/// (epoch ms 1_609_459_200_000, several years before the wall clock), so
/// associations are stamped with that date.
///
/// Mutation gate: if `SelectedDreamAuthority::admit` ignores the proposed
/// `now` and uses `self.now_millis` (wall clock) instead, every
/// `association.filed_at` will be near the wall clock, not 2021, and the
/// `(filed_at - 1_609_459_200_000).abs() < 60_000` assertion fails ✗.
#[test]
fn v2_dream_past_now_stamps_associations_with_admitted_instant() {
    // Known past instant: 2021-01-01T00:00:00Z = 1_609_459_200_000 ms epoch.
    // Years before the wall clock, so the difference is unambiguous.
    let known_past_ms: i64 = 1_609_459_200_000;
    let known_past_str = iso8601_utc(known_past_ms);

    // Pre-clone coord + handle before Dispatcher::new consumes the registry.
    let registry = EstateRegistry::new_inmemory();
    let coord = Arc::clone(&registry.coord);
    let handle = registry.default.handle.clone();
    let dispatcher = Dispatcher::new(
        registry,
        "ARIA_MCP_Rust", "test", "test-serial", Some(Arc::new(MonitoringProbe::enabled())),
    );

    // Plant three similar rows so the association sweep finds proximity pairs.
    for phrase in [
        "the api timeout is thirty seconds on all endpoints",
        "the api timeout is sixty seconds on all endpoints",
        "the api timeout is ninety seconds on all endpoints",
    ] {
        let r = call(
            &dispatcher,
            "moot_file_memory",
            serde_json::json!({
                "content": phrase,
                "subject": phrase,
                "location": "test/notes",
                "impatient": true
            }),
        );
        assert!(r.get("error").is_none(), "plant must not error: {r}");
    }

    // Run the dream with the known past timestamp and all-mode to maximise the
    // chance of associations being written.
    let result = call(
        &dispatcher,
        "moot_dream",
        serde_json::json!({
            "now": known_past_str,
            "associates": "all"
        }),
    );
    assert!(
        result.get("error").is_none(),
        "an in-range past now must not raise a transport error: {result}"
    );
    assert_eq!(
        result["result"]["isError"], false,
        "dream with admitted past now must complete: {result}"
    );

    // Verify the admitted instant was forwarded to the sweep.
    let associations = coord
        .lock()
        .unwrap()
        .recall_associations(&handle)
        .expect("recall associations after past-now dream");

    // If no associations were written, the proximity threshold wasn't met (very
    // low probability with three near-identical rows, but guard explicitly so
    // any failure is visible rather than silent).
    assert!(
        !associations.is_empty(),
        "expected at least one association from three similar planted rows; got zero — \
         the mutation gate cannot be verified"
    );

    // Every association must be stamped within 60 seconds (60,000 ms) of the
    // admitted past instant.  A wall-clock stamp would be years away
    // and fail this assertion.
    let margin_ms: i64 = 60_000;
    for assoc in &associations {
        let diff = (assoc.filed_at - known_past_ms).abs();
        assert!(
            diff < margin_ms,
            "association.filed_at must be close to admitted past ({known_past_str} = {known_past_ms} ms); \
             got {} ms — diff {} ms > {margin_ms} ms",
            assoc.filed_at,
            diff
        );
    }
}
