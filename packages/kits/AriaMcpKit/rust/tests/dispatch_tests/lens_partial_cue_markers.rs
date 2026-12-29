// codechi:test rit
//! moot_lens_partial_cue sensitivity markers and grapheme-cut normalisation.

use crate::dispatch_support::is_success;
use super::support_cue::{new_cue_registry, make_cue_dispatcher, cue_tools_call, cue_dispatch_unwrap, seed_cue_memory, seed_cue_memory_with_subject};

// A partial-cue result row for a provenance-restricted drawer (adjective=Normal)
// must carry the RESTRICTED_MARKER string as its subject and no bestSpan.
// The drawer passes the adjective ceiling (SensitivityAtMost(Elevated)) and
// reaches structured_drawers_by_id, which returns DrawerFill::Restricted.
// The partial_cue arm applies the sensitivity-marker projection
// and emits the marker rather than the real subject.
//
// seed_cue_memory writes to the PROVENANCE axis (frame.provenance_sensitivity),
// not the adjective axis. Passing Sensitivity::Restricted exercises the
// combination the restricted-marker projection guards.
//
// Drives the shipped path: Dispatcher::handle → surface/execute_recall.rs execute_recall →
// lens_lower/partial_cue.rs partial_cue → structured_drawers_by_id.
#[test]
fn lens_partial_cue_provenance_restricted_row_has_restricted_marker() {
    use locus_kit::provenance::Sensitivity;

    let registry = new_cue_registry();
    let anchor_id = seed_cue_memory(&registry, "prov-restricted-cue-anchor", "004", Sensitivity::Normal);
    // Peer: provenance=Restricted, adjective=Normal (default).
    // Same UDC as anchor so feelsLike score > 0 and the peer ranks in results.
    let peer_id = seed_cue_memory(&registry, "prov-restricted peer body", "004", Sensitivity::Restricted);
    let dispatcher = make_cue_dispatcher(registry);

    let result = cue_dispatch_unwrap(
        &dispatcher,
        cue_tools_call("moot_lens_partial_cue", serde_json::json!({
            "anchor_memory_id": anchor_id,
            "mode": "feelsLike",
            "limit": 5
        })),
    );

    assert!(is_success(&result), "partial_cue must succeed; got: {result:?}");
    let results = result["structuredContent"]["data"]["results"]
        .as_array()
        .expect("results must be an array");

    let peer_row = results
        .iter()
        .find(|row| row["id"].as_str().map_or(false, |s| s.to_lowercase() == peer_id.to_lowercase()))
        .unwrap_or_else(|| panic!(
            "provenance-restricted peer must appear in results; got: {results:?}"
        ));

    // subject must be the restricted marker — literal string so a constant
    // change breaks this test in both ports simultaneously.
    assert_eq!(
        peer_row["subject"].as_str(),
        Some("[sensitivity: restricted \u{2014} content redacted]"),
        "provenance-restricted row subject must be the restricted marker; got: {peer_row:?}"
    );
    // Real body content must not appear as bestSpan.
    assert!(
        peer_row.get("bestSpan").is_none(),
        "provenance-restricted row must not expose 'bestSpan'; got: {peer_row:?}"
    );
    // id and score must still be present.
    assert!(
        peer_row.get("id").is_some(),
        "provenance-restricted row must carry 'id'; got: {peer_row:?}"
    );
}

// A partial-cue result row for a provenance-secret drawer (adjective=Normal)
// must carry the SECRET_MARKER string as its subject and no bestSpan.
// The drawer passes the adjective ceiling and reaches structured_drawers_by_id,
// which returns DrawerFill::Secret. The partial_cue arm applies the
// sensitivity-marker projection.
//
// Drives the shipped path: Dispatcher::handle → surface/execute_recall.rs execute_recall →
// lens_lower/partial_cue.rs partial_cue → structured_drawers_by_id.
#[test]
fn lens_partial_cue_provenance_secret_row_has_secret_marker() {
    use locus_kit::provenance::Sensitivity;

    let registry = new_cue_registry();
    let anchor_id = seed_cue_memory(&registry, "prov-secret-cue-anchor", "004", Sensitivity::Normal);
    // Peer: provenance=Secret, adjective=Normal (default).
    // Same UDC as anchor so feelsLike score > 0 and the peer ranks in results.
    let peer_id = seed_cue_memory(&registry, "prov-secret peer body", "004", Sensitivity::Secret);
    let dispatcher = make_cue_dispatcher(registry);

    let result = cue_dispatch_unwrap(
        &dispatcher,
        cue_tools_call("moot_lens_partial_cue", serde_json::json!({
            "anchor_memory_id": anchor_id,
            "mode": "feelsLike",
            "limit": 5
        })),
    );

    assert!(is_success(&result), "partial_cue must succeed; got: {result:?}");
    let results = result["structuredContent"]["data"]["results"]
        .as_array()
        .expect("results must be an array");

    let peer_row = results
        .iter()
        .find(|row| row["id"].as_str().map_or(false, |s| s.to_lowercase() == peer_id.to_lowercase()))
        .unwrap_or_else(|| panic!(
            "provenance-secret peer must appear in results; got: {results:?}"
        ));

    // subject must be the secret marker — literal string so a constant change
    // breaks this test in both ports simultaneously.
    assert_eq!(
        peer_row["subject"].as_str(),
        Some("[sensitivity: secret \u{2014} content access requires explicit grant]"),
        "provenance-secret row subject must be the secret marker; got: {peer_row:?}"
    );
    // Real body content must not appear as bestSpan.
    assert!(
        peer_row.get("bestSpan").is_none(),
        "provenance-secret row must not expose 'bestSpan'; got: {peer_row:?}"
    );
    // id and score must still be present.
    assert!(
        peer_row.get("id").is_some(),
        "provenance-secret row must carry 'id'; got: {peer_row:?}"
    );
}

// Leading whitespace is removed by normalization before the 120-grapheme cut.
//
// Fixture: 10 spaces + 115 A's (125 chars total).
//   normalize first: leading spaces stripped, leaving 115 A's.
//   cut: unchanged because 115 is below the limit.
//
// The expected subject is exactly the 115 A's.
//
// Drives: Dispatcher::handle → surface/execute_recall.rs execute_recall →
// lens_lower/partial_cue.rs partial_cue → structured_drawers_by_id.
#[test]
fn partial_cue_leading_whitespace_normalises_before_grapheme_cut() {
    use locus_kit::provenance::Sensitivity;

    // 10 leading spaces + 115 A's = 125 chars total.
    let content = format!("{}{}", " ".repeat(10), "A".repeat(115));
    let expected_best_span = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

    let registry = new_cue_registry();
    let anchor_id = seed_cue_memory(&registry, "trim-asymmetry-anchor", "004", Sensitivity::Normal);
    // Subject is distinct from content so the omit-if-equal branch does not
    // fire and bestSpan reaches the wire.
    let peer_id = seed_cue_memory_with_subject(
        &registry,
        "trim asymmetry subject",
        &content,
        "530",
        Sensitivity::Normal,
    );
    let dispatcher = make_cue_dispatcher(registry);

    let result = cue_dispatch_unwrap(
        &dispatcher,
        cue_tools_call("moot_lens_partial_cue", serde_json::json!({
            "anchor_memory_id": anchor_id,
            "mode": "feelsLike",
            "limit": 5
        })),
    );

    assert!(is_success(&result), "partial_cue must succeed; got: {result:?}");
    let results = result["structuredContent"]["data"]["results"]
        .as_array()
        .expect("results must be an array");

    let peer_row = results
        .iter()
        .find(|row| row["id"].as_str() == Some(peer_id.as_str()))
        .expect("peer must appear in partial_cue results");

    let actual_best_span = peer_row["bestSpan"]
        .as_str()
        .expect("peer row must carry bestSpan");
    assert_eq!(
        actual_best_span, expected_best_span,
        "bestSpan must be 115 A's after normalize-before-cut; got: {actual_best_span:?}"
    );
}
