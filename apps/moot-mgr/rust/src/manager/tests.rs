// codechi:test rit
// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).

use super::*;
use super::build_dropbox_summaries_from_aggregates::build_dropbox_summaries_from_aggregates;
use super::encode_q16_base64::encode_q16_base64;
use crate::api_payloads::{AriaCommunityDescriptor, StoredGraphPayload};
use observer_sink::{DropboxMetricAggregate, EventRow};
use test_daemon_stub::{DaemonStub, StubResponse};

// The loopback daemon stub of the integration program (tests/integration/main.rs), shared
// with these unit tests, which use only part of it.
#[allow(dead_code)]
#[path = "../../tests/common/daemon_stub.rs"]
mod test_daemon_stub;

// Twin of Swift's parse test: Rust compares stored timestamp text without parsing it.
#[test]
fn observer_text_parses_pre_gregorian_aggregate_timestamp() {
    let aggregates = [DropboxMetricAggregate {
        dropbox_id: "d".to_string(),
        metric_count: 1,
        last_metric_ts: Some("1494-09-01T21:19:59.877Z".to_string()),
    }];
    for (ts_epoch, expected) in [
        (-15_000_000_000.124, "1494-09-01T21:19:59.877Z"),
        (-15_000_000_000.122, "1494-09-01T21:19:59.878Z"),
    ] {
        let events = [EventRow {
            row_id: uuid::Uuid::nil(),
            kind: "event".to_string(),
            noun_type: 0,
            estate_row_id: String::new(),
            estate: String::new(),
            ts_epoch,
            dropbox_id: "d".to_string(),
        }];
        let summaries = build_dropbox_summaries_from_aggregates(&aggregates, &events);
        assert_eq!(summaries.len(), 1);
        assert_eq!(summaries[0].last_seen_iso.as_deref(), Some(expected), "event {ts_epoch}");
    }
}

/// An `FdcFacts` stand-in that builds no FDC bundle: `label` answers the same value
/// for every code, the artifacts report available, and the data version is "fake".
struct FakeFdc {
    label: Option<String>,
}

impl FdcFacts for FakeFdc {
    fn label(&self, _code: &str) -> Option<String> {
        self.label.clone()
    }

    fn is_available(&self) -> bool {
        true
    }

    fn data_version(&self) -> String {
        "fake".to_string()
    }
}

// ── compact parallel-array wire format — size and shape contract ────

#[test]
fn graph_payload_wire_format_omits_dropped_fields() {
    // Build a 50 k-node, 70 k-edge compact GraphPayload and verify:
    //  - payload is under 5 MB (target for 50k nodes / 70k edges)
    //  - "ids" key present (parallel-array format)
    //  - "nodes" key absent (no per-object format)
    //  - "source" / "target" keys absent (edges are index-pair arrays)
    //  - "createdTs" appears once (as the parallel-array key, not per-node)
    //  - dropped fields (nounType, lastActiveTs, decayedWeight) absent
    //  - "codes"/"codeIndex" dictionary-encode ~135 distinct codes across
    //    the 50k nodes and the payload stays under the 5 MB ceiling
    use crate::api_payloads::{CompactEdge, GraphPayload};
    use std::collections::HashMap;

    let n = 50_000usize;
    let ids: Vec<String>       = (0..n).map(|i| format!("{:08x}-0000-0000-0000-{:012x}", i, i)).collect();
    let community_id: Vec<i64> = (0..n).map(|i| (i as i64) % 16).collect();
    let centrality: Vec<f64>   = vec![0.5; n];
    let anomaly: Vec<bool>     = vec![false; n];
    let created_ts: Vec<Option<String>> = vec![None; n];
    let tombstoned: HashMap<String, String> = HashMap::new();

    // ~135 distinct classification codes cycled across the 50k nodes —
    // the dictionary stays sized to the distinct-code count, not the
    // node count, so this must not meaningfully move the payload size.
    let distinct_code_count = 135usize;
    let codes: Vec<String> = (0..distinct_code_count).map(|i| format!("{:03}", i)).collect();
    let code_index: Vec<i64> = (0..n).map(|i| (i % distinct_code_count) as i64).collect();

    // 70k edges using sequential index pairs so endpoint indices are valid.
    let edges: Vec<CompactEdge> = (0u64..70_000)
        .map(|i| {
            let si = (i as usize) % n;
            let ti = (i as usize + 1) % n;
            CompactEdge {
                si, ti, w: 0.8, et: 0,
                // Worst common case: every explicit tunnel owns a birth.
                born: Some(0), dead: None,
            }
        })
        .collect();

    let payload = GraphPayload {
        ids,
        community_id,
        centrality,
        anomaly,
        created_ts,
        tombstoned,
        codes,
        code_index,
        position_q16: encode_q16_base64(&vec![0; n * 3]),
        representatives: vec![],
        edges,
        edge_time_origin: Some(1_700_000_000),
        communities: vec![],
        folds: vec![],
        bridges: vec![],
        topology_version: 3,
        coordinate_frame_version: 1,
        view_level: "full".to_string(),
        focus_key: None,
        activity_ids: vec![],
        activity_keys: vec![],
        total_node_count: n,
        total_edge_count: 70_000,
        lod_truncated: false,
        analytics: vec![],
        structure_pending: false,
        pending: vec![],
        generated_ts: Some("2026-07-05T00:00:00Z".to_string()),
        estate: "test".to_string(),
        snapshot_ts: "2026-07-05T00:00:00Z".to_string(),
    };

    let json = serde_json::to_string(&payload).expect("serialise must succeed");

    // --- Size gate: compact format + code dictionary and within 5 MB ceiling ---
    assert!(
        json.len() < 5_000_000,
        "50k-node/70k-edge payload with 135-code dictionary must be < 5 MB (compact format); got {} bytes",
        json.len()
    );

    // --- Format gate: parallel-array keys present ---
    assert!(json.contains("\"ids\""),        "\"ids\" key must appear in compact format");
    assert!(json.contains("\"communityId\""),"\"communityId\" key must appear in compact format");
    assert!(json.contains("\"codes\""),      "\"codes\" key must appear (V2-P1b dictionary)");
    assert!(json.contains("\"codeIndex\""),  "\"codeIndex\" key must appear (V2-P1b dictionary)");

    // --- Format gate: per-object keys absent ---
    assert!(!json.contains("\"nodes\""),  "\"nodes\" key must NOT appear (compact format)");
    assert!(!json.contains("\"source\""), "\"source\" edge key must NOT appear (compact format)");
    assert!(!json.contains("\"target\""), "\"target\" edge key must NOT appear (compact format)");

    // --- Dropped-field gate ---
    assert!(!json.contains("\"nounType\""),      "nounType must not appear in wire output");
    assert!(!json.contains("\"lastActiveTs\""),  "lastActiveTs must not appear in wire output");
    assert!(!json.contains("\"decayedWeight\""), "decayedWeight must not appear in wire output");

    // createdTs appears exactly once — as the parallel-array key, not per-node.
    let created_ts_key_count = json.matches("\"createdTs\"").count();
    assert_eq!(
        created_ts_key_count, 1,
        "\"createdTs\" must appear exactly once (as the array key); got {}",
        created_ts_key_count
    );
}

// The store-backed graph payload tests that need no FDC stand-in are in the
// integration program, tests/integration/manager_inline_tests.rs.


// ── community enrichment ──

mod contract_coverage {
    use super::*;

    /// A known community code retains its label, id and size (MOOT_MGR_SPEC:463-466).
    #[test]
    fn enrich_communities_passes_known_code_label_through() {
        let enriched = MootManager::enrich_communities(
            &[AriaCommunityDescriptor {
                id: 3,
                size: 7,
                dominant_udc_code: Some("006".into()),
                ..Default::default()
            }],
            &FakeFdc { label: Some("L".into()) },
        );
        assert_eq!(enriched.len(), 1);
        assert_eq!(enriched[0].id, 3);
        assert_eq!(enriched[0].size, 7);
        assert_eq!(enriched[0].code.as_deref(), Some("006"));
        assert_eq!(enriched[0].label.as_deref(), Some("L"));
    }
}

#[test]
fn enrich_communities_treats_000_as_unclassified() {
    // The fake labels every code, so a null label can come only from the "000" filter.
    let enriched = MootManager::enrich_communities(
        &[AriaCommunityDescriptor {
            id: 3,
            size: 7,
            dominant_udc_code: Some("000".into()),
            ..Default::default()
        }],
        &FakeFdc { label: Some("x".into()) },
    );
    assert_eq!(enriched.len(), 1);
    assert_eq!(enriched[0].id, 3);
    assert_eq!(enriched[0].size, 7);
    assert!(enriched[0].code.is_none());
    assert!(enriched[0].label.is_none());
}

#[test]
fn enrich_communities_empty_or_absent_code_yields_nulls() {
    let enriched = MootManager::enrich_communities(
        &[
            AriaCommunityDescriptor { id: 0, size: 5, dominant_udc_code: Some("".into()), ..Default::default() },
            AriaCommunityDescriptor { id: 1, size: 2, dominant_udc_code: None, ..Default::default() },
        ],
        &FakeFdc { label: Some("x".into()) },
    );
    assert!(enriched[0].code.is_none() && enriched[0].label.is_none());
    assert!(enriched[1].code.is_none() && enriched[1].label.is_none());
}

#[test]
fn enriched_community_wire_shape_is_id_code_label_size() {
    // The wire object always carries all four keys, with explicit nulls
    // for absent code/label — and the ARIA-side key name never leaks.
    let enriched = MootManager::enrich_communities(
        &[AriaCommunityDescriptor {
            id: 4,
            size: 1,
            dominant_udc_code: None,
            ..Default::default()
        }],
        &FakeFdc { label: Some("x".into()) },
    );
    let json = serde_json::to_value(&enriched[0]).expect("serialize");
    let obj = json.as_object().expect("object");
    let mut keys: Vec<&str> = obj.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(keys, ["code", "id", "label", "size"]);
    assert!(obj["code"].is_null());
    assert!(obj["label"].is_null());
    let text = serde_json::to_string(&enriched).expect("serialize");
    assert!(!text.contains("dominantUdcCode"));
}

#[test]
fn stored_snapshot_communities_decode_and_enrich() {
    // Snapshot envelope with governor descriptors decodes tolerantly
    // (older daemons omit dominantUdcCode) and enriches to wire shape.
    let wire = r#"{"nodes":[],"edges":[],"structurePending":false,
                   "communities":[{"id":0,"size":4,"dominantUdcCode":"000"},
                                  {"id":1,"size":2}]}"#;
    let stored: StoredGraphPayload = serde_json::from_str(wire).expect("decode");
    let raw = stored.communities.expect("communities present");
    let enriched = MootManager::enrich_communities(&raw, &FakeFdc { label: Some("x".into()) });
    assert_eq!(enriched.len(), 2);
    assert!(enriched[0].code.is_none());
    assert!(enriched[1].code.is_none());
}

// ── lattice payloads ──

#[test]
fn proxy_lattice_parse_valid_daemon_response() {
    // A stub daemon answers /api/lattice with a sample response: two UDC codes. No
    // labels are required from the frame in the assertion.
    let stub = DaemonStub::spawn(vec![(
        "/api/lattice",
        StubResponse::json(200, r#"{"addresses":[{"code":"540","count":12},{"code":"006.6","count":3}]}"#),
    )]);
    let base = stub.base_url();
    let snap = proxy_lattice_snapshot_with(Some(base.as_str()), &FakeFdc { label: None });

    assert!(stub.was_requested("/api/lattice"), "the proxy must query /api/lattice");
    assert!(!snap.pending, "successfully decoded response must not be pending");
    assert_eq!(snap.addresses.len(), 2);
    assert_eq!(snap.addresses[0].code, "540");
    assert_eq!(snap.addresses[0].count, 12);
    assert_eq!(snap.addresses[1].code, "006.6");
    assert_eq!(snap.addresses[1].count, 3);
    // The fake answers no label for any code, so this test builds no FDC bundle.
}
