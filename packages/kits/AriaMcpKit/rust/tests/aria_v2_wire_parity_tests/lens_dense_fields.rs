// codechi:test rit
use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};
use serde_json::json;

use super::support::{call, data, is_success, seed_no_subject, seed_normal};

// ---------------------------------------------------------------------------
// Dense-field presence for moot_lens_keystones and moot_lens_trust_synthesis
// via Dispatcher::handle.
//
// Guards against dense fields being dropped from every lens row.
//
// - keystones admissible row carries subject + bestSpan + eventTime.
// - trust_synthesis admissible row carries subject + bestSpan + eventTime.
// - value parity for no-subject drawer and multiline content: both ports
//   assert the SAME literals, "(no subject)" and "line one line two".
// ---------------------------------------------------------------------------

// moot_lens_keystones admissible rows carry dense fields.
#[test]
fn lens_keystones_dense_fields_present_for_admissible_row() {
    // TRANSIENT: no charter drawers, so the node-topology provider has no
    // tree edges. recall_tunnels returns only stored tunnels, keeping the
    // keystones graph deterministic and containing only the drawers we seed.
    use aria_mcp::estate_registry::EstateOpening;
    let registry = EstateRegistry::new_inmemory_with(EstateOpening::TRANSIENT);
    // Seed two drawers into the same wing so hub has outbound tunnel degree.
    let hub_id = seed_no_subject(&registry, "hub-dense-b1", "b1-wing");
    let spoke_id = seed_no_subject(&registry, "spoke-dense-b1", "b1-wing");
    // Link hub → spoke so hub becomes a keystone.
    {
        use locus_kit::frames::TunnelCaptureFrame;
        let coord = registry.coord.lock().unwrap();
        let estate = coord.estate_for(&registry.default.handle)
            .expect("estate must be open");
        let mut frame = TunnelCaptureFrame::new(
            "b1-wing", "r", "b1-wing", "r", "relates", "test");
        frame.source_drawer_id = Some(hub_id.clone());
        frame.target_drawer_id = Some(spoke_id.clone());
        estate.capture_tunnel(frame, 1_700_000_000_000)
            .expect("tunnel capture");
    }

    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let result = call(&dispatcher, "moot_lens_keystones", json!({ "wing": "b1-wing" }));
    assert!(is_success(&result), "keystones must succeed: {result}");

    let keystones = data(&result)["keystones"]
        .as_array()
        .expect("keystones array must be present");
    assert!(!keystones.is_empty(), "at least one keystone must be returned");

    // The hub is the only connected node — it must be the top keystone.
    let hub_row = keystones
        .iter()
        .find(|k| k["id"].as_str().map_or(false, |s| s.to_lowercase() == hub_id.to_lowercase()))
        .unwrap_or_else(|| panic!("hub must appear in keystones; got: {keystones:?}"));

    assert!(
        hub_row.get("subject").is_some(),
        "admissible keystone row must carry 'subject'; got: {hub_row}"
    );
    assert!(
        hub_row.get("bestSpan").is_some(),
        "admissible keystone row must carry 'bestSpan'; got: {hub_row}"
    );
    assert!(
        hub_row.get("eventTime").is_some(),
        "admissible keystone row must carry 'eventTime'; got: {hub_row}"
    );
}

// moot_lens_trust_synthesis admissible rows carry dense fields.
#[test]
fn lens_trust_synthesis_dense_fields_present_for_admissible_row() {
    let registry = EstateRegistry::new_inmemory();
    let id = seed_normal(&registry, "trust-dense-b2");

    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let result = call(&dispatcher, "moot_lens_trust_synthesis", json!({}));
    assert!(is_success(&result), "trust_synthesis must succeed: {result}");

    let ranked = data(&result)["rankedIDs"]
        .as_array()
        .expect("rankedIDs array must be present");

    let row = ranked
        .iter()
        .find(|r| r["id"].as_str().map_or(false, |s| s.to_lowercase() == id.to_lowercase()))
        .unwrap_or_else(|| panic!("seeded drawer must appear in rankedIDs; got: {ranked:?}"));

    assert!(
        row.get("subject").is_some(),
        "admissible ranked row must carry 'subject'; got: {row}"
    );
    assert!(
        row.get("bestSpan").is_some(),
        "admissible ranked row must carry 'bestSpan'; got: {row}"
    );
    assert!(
        row.get("eventTime").is_some(),
        "admissible ranked row must carry 'eventTime'; got: {row}"
    );
}

// Wire parity: no-subject drawer with multiline content.
//
// The literals below are shared with the Swift port. Changing them requires
// changing both ports' gates together.
//
// subject: "(no subject)"     — NO_SUBJECT_MARKER (result_composer.rs)
// bestSpan: "line one line two" — normalize_value("line one\nline two")
#[test]
fn lens_parity_no_subject_and_multiline_content() {
    // TRANSIENT: same rationale as
    // `lens_keystones_dense_fields_present_for_admissible_row`: empty node tree keeps keystones
    // graph isolated to the drawers we explicitly seed.
    use aria_mcp::estate_registry::EstateOpening;
    let registry = EstateRegistry::new_inmemory_with(EstateOpening::TRANSIENT);
    // Content has an embedded newline. subject is None (CaptureFrame::new
    // sets subject: None), so candidate_from_drawer returns NO_SUBJECT_MARKER.
    let hub_id = seed_no_subject(&registry, "line one\nline two", "b5-wing");
    // Spokes are seeded into the same wing so hub has outbound tunnel degree.
    let s1 = seed_no_subject(&registry, "spoke-b5-a", "b5-wing");
    let s2 = seed_no_subject(&registry, "spoke-b5-b", "b5-wing");
    {
        // Add tunnels so hub accumulates centrality and is classified as a keystone.
        use locus_kit::frames::TunnelCaptureFrame;
        let coord = registry.coord.lock().unwrap();
        let estate = coord.estate_for(&registry.default.handle)
            .expect("estate must be open");
        for spoke_id in &[&s1, &s2] {
            let mut frame = TunnelCaptureFrame::new(
                "b5-wing", "r", "b5-wing", "r", "relates", "test");
            frame.source_drawer_id = Some(hub_id.clone());
            frame.target_drawer_id = Some(spoke_id.to_string());
            estate.capture_tunnel(frame, 1_700_000_000_000)
                .expect("tunnel b5");
        }
    }

    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let result = call(&dispatcher, "moot_lens_keystones", json!({ "wing": "b5-wing" }));
    assert!(is_success(&result), "keystones must succeed: {result}");

    let keystones = data(&result)["keystones"]
        .as_array()
        .expect("keystones array");

    let hub_row = keystones
        .iter()
        .find(|k| k["id"].as_str().map_or(false, |s| s.to_lowercase() == hub_id.to_lowercase()))
        .unwrap_or_else(|| panic!("hub must appear in keystones; got: {keystones:?}"));

    // Shared with the Swift port: change both or neither.
    assert_eq!(
        hub_row["subject"].as_str().unwrap_or(""),
        "(no subject)",
        "no-subject drawer must emit \"(no subject)\", not \"-\"; got: {:?}", hub_row["subject"]
    );
    assert_eq!(
        hub_row["bestSpan"].as_str().unwrap_or(""),
        "line one line two",
        "multiline content must normalize to a single line; got: {:?}", hub_row["bestSpan"]
    );
}
