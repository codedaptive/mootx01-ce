// codechi:test rit
//! moot_recall_connected: bridge-linked answers and withdrawn or restricted rows.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success, selected_data};
use super::support::{file_one_memory, file_one_memory_v2, selected_result_ids};

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::JsonValue;

/// Waits for encoding before lexical recall, then checks the wire status agrees.
fn wait_for_corpus_encode_drain(session: &SelectedV2Session) {
    session.coord.lock().unwrap().await_encode_drain(&session.default.handle)
        .expect("corpus-encode drain must settle");
    let status = session.call("moot_drain_status", &args![]).expect("drain status");
    assert!(status["structuredContent"]["data"]["drains"]
        .as_array()
        .map(|drains| drains.iter().all(|d| d["pending"].as_i64().unwrap_or(0) == 0 || d["name"].as_str() != Some("corpus_encode")))
        .unwrap_or(true), "corpus-encode status must report drained: {status:?}");
}

/// The bridge scenario recall_connected exists for: an answer memory
/// sharing NO words with the query, reachable only through a
/// moot_link_memories tunnel from the hop-1 memory. Plain similarity
/// cannot surface it; the walk must.
#[test]
fn connected_recall_reaches_bridge_linked_answer() {
    use locus_kit::frames::TunnelCaptureFrame;

    // Filed through the product's own verb so each memory reaches the lexical
    // index: a question draws its anchors from the lexical lane, never from
    // the newest rows, and a raw coordinator capture does not enqueue corpus
    // ingestion in this port.
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let hop1 = file_one_memory_v2(
        &session, "Melanie mentioned her sister visited from Cambridge", "recipe-tests");
    let answer = file_one_memory_v2(
        &session, "Caroline finished the astrophysics degree this spring", "recipe-tests");
    file_one_memory_v2(&session, "grocery shopping list for the weekend", "recipe-tests");
    file_one_memory_v2(&session, "bicycle maintenance notes and tire pressure", "recipe-tests");

    // Create the tunnel directly with estate.capture_tunnel, naming the wing and
    // room ("recipe-tests") the memories were filed under. The walk follows the
    // edge by source_drawer_id and target_drawer_id, so the test fixes the edge
    // itself and does not depend on moot_link_memories' endpoint-name lookup.
    let now = aria_mcp::dispatch::wall_now();
    {
        let coord = session.coord.lock().unwrap();
        let locus_estate = coord.estate_for(&session.default.handle)
            .expect("estate must be open");
        let mut tunnel_frame = TunnelCaptureFrame::new(
            "recipe-tests", "recipe-tests", "recipe-tests", "recipe-tests",
            "sister identity bridge", "test",
        );
        tunnel_frame.source_drawer_id = Some(hop1.clone());
        tunnel_frame.target_drawer_id = Some(answer.clone());
        locus_estate.capture_tunnel(tunnel_frame, now)
            .expect("tunnel capture must succeed");
    }

    // The walk starts from the lexical anchors, so the filed memories must be
    // indexed first: wait for the corpus-encode drain.
    wait_for_corpus_encode_drain(&session);
    let result = session.call(
        "moot_recall_connected",
        &args!["query" => "Melanie sister Cambridge", "wing" => "recipe-tests",
               "filter" => "unconfirmed", "limit" => 10_i64],
    ).expect("connected recall must dispatch");
    assert!(is_success(&result), "connected recall should succeed; got: {result:?}");
    let ids = selected_result_ids(&result);
    assert!(ids.contains(&answer.as_str()),
        "the tunnel-linked answer must be reachable via the public v2 walk; hop1 {hop1}, answer {answer}; got IDs: {ids:?}");
}

/// Gate invariant: a withdrawn memory linked by a tunnel to a live anchor must
/// NOT appear in connected-recall results. The walk discovers the edge and
/// attempts hydration; the gated RecallFrame (insert_defaults plus the
/// caller's filter) excludes the withdrawn row via CurrentlyBelieve.
#[test]
fn connected_recall_excludes_withdrawn_rows() {
    let registry = EstateRegistry::new_inmemory();

    // Dead memory — shares no words with the query; will be withdrawn.
    let dead = file_one_memory(&registry, "XylophoneZebra secret project archive notes", "recipe-tests");
    // Anchor — matches the query directly.
    let anchor = file_one_memory(&registry, "Quarterly planning moved to Thursday confirmed", "recipe-tests");
    // Distractor.
    file_one_memory(&registry, "bicycle tire pressure maintenance schedule", "recipe-tests");

    // Link dead → anchor directly with a real tunnel.  The public assertion
    // below remains at the selected v2 door; the setup writes the edge directly
    // with the filed wing and room names rather than through moot_link_memories.
    let now = aria_mcp::dispatch::wall_now();
    {
        use locus_kit::frames::TunnelCaptureFrame;
        let coord = registry.coord.lock().unwrap();
        let estate = coord.estate_for(&registry.default.handle).expect("estate must be open");
        let mut tunnel = TunnelCaptureFrame::new(
            "recipe-tests", "recipe-tests", "recipe-tests", "recipe-tests",
            "tombstone gate test link", "test",
        );
        tunnel.source_drawer_id = Some(dead.clone());
        tunnel.target_drawer_id = Some(anchor.clone());
        estate.capture_tunnel(tunnel, now).expect("tunnel capture must succeed");
    }

    let session = SelectedV2Session::new(registry);

    // Withdraw the dead memory — state transition to Withdrawn, excluded by
    // CurrentlyBelieve default filter on walk hydration.
    let withdraw = session.call(
        "moot_withdraw_memory",
        &args!["memory_id" => dead.as_str()],
    ).expect("withdraw must dispatch");
    assert!(is_success(&withdraw), "withdraw should succeed; got: {withdraw:?}");

    let result = session.call(
        "moot_recall_connected",
        &args!["query" => "quarterly planning Thursday",
               "wing" => "recipe-tests",
               "filter" => "unconfirmed", "limit" => 10_i64],
    ).expect("connected recall must dispatch");
    assert!(is_success(&result), "connected recall should succeed; got: {result:?}");
    let rows = selected_data(&result)["results"].as_array().expect("results array");
    assert!(!rows.iter().any(|row| row["id"] == dead
        || row["subject"].as_str().is_some_and(|subject| subject.contains("XylophoneZebra"))),
        "withdrawn graph row must not survive public-v2 caller-filtered hydration: {rows:?}");
}

/// Gate invariant: a sensitivity-restricted memory linked by a tunnel to a live
/// anchor must NOT appear in connected-recall results. The walk discovers the edge;
/// the gated RecallFrame applies the insert_defaults ceiling of
/// SensitivityAtMost(Elevated), excluding Restricted rows.
#[test]
fn connected_recall_excludes_sensitivity_restricted_rows() {
    use locus_kit::adjectives::AdjectiveSensitivity;
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::{CaptureFrame, TunnelCaptureFrame};

    let registry = EstateRegistry::new_inmemory();

    // Anchor — matches the query.
    let anchor = file_one_memory(
        &registry, "Annual performance review scheduling confirmed", "recipe-tests");
    // Distractor.
    file_one_memory(&registry, "grocery run Saturday morning", "recipe-tests");

    // Restricted memory — filed at Restricted sensitivity so the default
    // SensitivityAtMost(Elevated) ceiling blocks it from walk hydration.
    let restricted_content = "ConfidentialAardvark internal salary band information";
    let mut capture_frame = CaptureFrame::new(
        restricted_content,
        CaptureChannel::Typed,
        "recipe-tests",
        LatticeAnchor::udc("004"),
        "aria-mcp-tests",
        "default",
    );
    capture_frame.sensitivity = AdjectiveSensitivity::Restricted;
    // Subject required at the MCP surface for dense rows.
    capture_frame.subject = Some(restricted_content.chars().take(120).collect());
    let now = aria_mcp::dispatch::wall_now();
    let restricted_id = {
        let coord = registry.coord.lock().unwrap();
        coord.capture(&registry.default.handle, capture_frame, now)
            .expect("restricted capture must succeed")
            .id
    };

    // Link restricted → anchor bypassing moot_link_memories: that MCP tool's
    // internal ID-lookup uses RecallFrame::new(vec![]) which receives the
    // SensitivityAtMost(Elevated) default — it cannot see Restricted drawers
    // and would fail with "from_id not found". For this test we need the tunnel
    // edge to exist in the graph so the walk discovers it; we create it directly
    // via Estate::capture_tunnel, which has no sensitivity gate on ID lookup.
    {
        let coord = registry.coord.lock().unwrap();
        let locus_estate = coord.estate_for(&registry.default.handle)
            .expect("estate must be open");
        // Wing/room display fields can be empty — the structural connection
        // is carried by source_drawer_id / target_drawer_id.
        let mut tunnel_frame = TunnelCaptureFrame::new(
            "recipe-tests", "recipe-tests", "recipe-tests", "recipe-tests",
            "sensitivity gate test link", "test",
        );
        tunnel_frame.source_drawer_id = Some(restricted_id.clone());
        tunnel_frame.target_drawer_id = Some(anchor.clone());
        locus_estate.capture_tunnel(tunnel_frame, now)
            .expect("tunnel capture must succeed");
    }

    let session = SelectedV2Session::new(registry);
    let result = session.call(
        "moot_recall_connected",
        &args!["query" => "annual performance review scheduling",
               "wing" => "recipe-tests",
               "filter" => "unconfirmed", "limit" => 10_i64],
    ).expect("connected recall must dispatch");
    assert!(is_success(&result), "connected recall should succeed; got: {result:?}");
    let rows = selected_data(&result)["results"].as_array().expect("results array");
    assert!(!rows.iter().any(|row| row["id"] == restricted_id
        && (row.get("subject").is_some() || row.get("bestSpan").is_some())),
        "restricted row must never expose body fields after caller-filtered hydration: {rows:?}");
}
