// codechi:test rit
//! moot_lens_partial_cue result rows: best span, row keys, subject and normalisation.

use crate::dispatch_support::is_success;
use super::support_cue::{new_cue_registry, make_cue_dispatcher, cue_tools_call, cue_dispatch_unwrap, seed_cue_memory, seed_cue_memory_with_subject};

#[test]
fn lens_partial_cue_row_carries_best_span() {
    // A partial-cue result row for an admissible drawer whose subject and content
    // are different must carry bestSpan equal to the normalised content body.
    // Drives the shipped path: Dispatcher::handle → surface/execute_recall.rs execute_recall →
    // lens_lower/partial_cue.rs partial_cue → project_data LensPartialCue arm.
    //
    // Fixture:
    //   anchor: Normal, UDC "004" — probe anchor, not returned in results.
    //   peer:   Normal, UDC "530" — feelsLike score > 0 (same structure block,
    //           different concept block), so the peer appears in results.
    //   peer subject: "partial cue best span subject" (distinct from content).
    //   peer content: "partial cue best span content distinct from subject".
    //   Expected bestSpan: the normalised content string (both conditions for
    //   omission are false — content is non-empty and != subject after normalise).
    //
    // Port parity: this literal is a shared wire-contract fixture that both ports assert.
    use locus_kit::provenance::Sensitivity;

    // These literal strings are the wire contract. Both ports assert them.
    let expected_best_span = "partial cue best span content distinct from subject";

    let registry = new_cue_registry();
    let anchor_id = seed_cue_memory(
        &registry, "partial-cue-span-anchor", "004", Sensitivity::Normal);
    let peer_id = seed_cue_memory_with_subject(
        &registry,
        "partial cue best span subject",
        expected_best_span,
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

    // The anchor is not in its own cue results; the peer is the only candidate.
    let peer_row = results
        .iter()
        .find(|row| row["id"].as_str() == Some(peer_id.as_str()))
        .expect("peer must appear in partial_cue results");

    let actual_best_span = peer_row["bestSpan"]
        .as_str()
        .expect("peer row must carry bestSpan — partial_cue must hydrate it");
    assert_eq!(
        actual_best_span, expected_best_span,
        "bestSpan must equal the normalised content body; got: {actual_best_span:?}"
    );
}

#[test]
fn partial_cue_row_keys_and_ssc_facts_match_port_contract() {
    use locus_kit::provenance::Sensitivity;

    let expected_keys = ["bestSpan", "eventTime", "id", "room", "score", "sscFacts", "subject"];
    let expected_ssc_facts = "kind: meeting, entity: row parity";
    let registry = new_cue_registry();
    let anchor_id = seed_cue_memory(
        &registry, "partial-cue-row-contract-anchor", "004", Sensitivity::Normal);
    let peer_id = seed_cue_memory_with_subject(
        &registry,
        "partial cue row contract subject",
        "partial cue row contract content",
        "530",
        Sensitivity::Normal,
    );
    {
        let coord = registry.coord.lock().unwrap();
        let estate = coord.estate_for(&registry.default.handle).expect("estate");
        estate
            .set_ssc_facts_at(&peer_id, Some(expected_ssc_facts), 1_700_000_000_000)
            .expect("set peer SSC facts");
    }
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
    let mut actual_keys: Vec<&str> = peer_row
        .as_object()
        .expect("peer row must be an object")
        .keys()
        .map(String::as_str)
        .collect();
    actual_keys.sort_unstable();
    assert_eq!(actual_keys, expected_keys);
    assert_eq!(peer_row["sscFacts"], serde_json::json!(expected_ssc_facts));
}

#[test]
fn partial_cue_row_omits_subject_key_when_drawer_has_none() {
    // A partial-cue result row for an admissible drawer that has no stored
    // subject must carry no "subject" key at all — not "(no subject)", not
    // an empty string, not null. Both ports must agree.
    //
    // Drives the shipped path: Dispatcher::handle → surface/execute_recall.rs execute_recall
    // → lens_lower/partial_cue.rs partial_cue → structured_drawers_by_id.
    //
    // Neuter gate: if structured_drawers_by_id substitutes NO_SUBJECT_MARKER
    // ("(no subject)") the assertion fires because the key is present.
    use locus_kit::provenance::Sensitivity;

    let registry = new_cue_registry();
    let anchor_id = seed_cue_memory(
        &registry, "absent-subject-anchor", "004", Sensitivity::Normal);
    // Peer has no subject — seed_cue_memory does not set CaptureFrame.subject.
    let peer_id = seed_cue_memory(
        &registry, "absent subject peer content", "530", Sensitivity::Normal);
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

    assert!(
        peer_row.get("subject").is_none(),
        "row for drawer without subject must not carry subject key; got row: {peer_row:?}"
    );
}

#[test]
fn partial_cue_row_normalises_before_truncating_best_span() {
    // BestSpan is normalized before it is cut at 120 grapheme clusters.
    // The order and unit are visible with collapsible whitespace before the cut
    // point and a multi-scalar emoji exactly at the boundary.
    //
    // Fixture: 50 'A's, five newlines, 100 'B's (155 chars total).
    //   normalize first: "AAAA...AAAA BBBB...BBBB" (151 graphemes)
    //   then cut:        50 A's + space + 69 B's (120 graphemes)
    //
    // Drives the shipped path: Dispatcher::handle → surface/execute_recall.rs execute_recall
    // → lens_lower/partial_cue.rs partial_cue → structured_drawers_by_id.
    //
    // Port parity: both expected literals are shared wire-contract fixtures.
    use locus_kit::provenance::Sensitivity;

    // 50 A's + 5 newlines + 100 B's (155 chars; crosses the 120-char cut).
    let content = format!("{}\n\n\n\n\n{}", "A".repeat(50), "B".repeat(100));
    let expected_best_span = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB";
    let emoji_content = format!("{}👨‍👩‍👧‍👦TAIL", "C".repeat(119));
    let expected_emoji_best_span = "CCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCC👨‍👩‍👧‍👦";

    let registry = new_cue_registry();
    let anchor_id = seed_cue_memory(
        &registry, "truncation-order-anchor", "004", Sensitivity::Normal);
    // Peer: subject is distinct from content so the omit-if-equal branch does
    // not fire and bestSpan reaches the wire.
    let peer_id = seed_cue_memory_with_subject(
        &registry,
        "truncation order subject",
        &content,
        "530",
        Sensitivity::Normal,
    );
    let emoji_peer_id = seed_cue_memory_with_subject(
        &registry,
        "grapheme boundary subject",
        &emoji_content,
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
        "bestSpan must normalize before cutting (50 A's + space + 69 B's); got: {actual_best_span:?}"
    );

    let emoji_row = results
        .iter()
        .find(|row| row["id"].as_str() == Some(emoji_peer_id.as_str()))
        .expect("emoji peer must appear in partial_cue results");
    let actual_emoji_best_span = emoji_row["bestSpan"]
        .as_str()
        .expect("emoji peer row must carry bestSpan");
    assert_eq!(
        actual_emoji_best_span, expected_emoji_best_span,
        "bestSpan must retain the complete grapheme at boundary 120; got: {actual_emoji_best_span:?}"
    );
}
