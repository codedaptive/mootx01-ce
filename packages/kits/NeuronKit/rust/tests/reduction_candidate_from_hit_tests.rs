// codechi:test rit
//! Room resolution for `ReductionCandidate::from_hit`. Parity guard for the
//! Swift `NeuronKit.ReductionCandidate.from(hit:coarseRank:nodeNames:)`.
//!
//! A candidate's `room` is the room's display name, looked up in the node tree
//! through `node_names` (keyed by the drawer's `parent_node_id`). It is never
//! the raw node identifier. A node id the map does not hold yields an empty
//! room, and an unhydrated hit (no drawer) yields an empty room and empty
//! content. The three vectors carry the same values as the Swift twin
//! `Tests/NeuronKitTests/ReductionCandidateFromHitTests.swift`.

use std::collections::HashMap;

use genius_locus_kit::recall::{RecallHit, RecallScoreVector};
use locus_kit::drawer::Drawer;
use neuron_kit::ReductionCandidate;

/// The node tree the vectors resolve against: `node-1` is the room "Roadmap"
/// in the wing "Projects". `node-2` is deliberately absent from the map.
fn node_names() -> HashMap<String, (String, String)> {
    let mut names = HashMap::new();
    names.insert(
        "node-1".to_string(),
        ("Projects".to_string(), "Roadmap".to_string()),
    );
    names
}

/// A hit carrying a hydrated drawer filed under `parent_node_id`.
fn hydrated_hit(id: &str, parent_node_id: &str) -> RecallHit {
    RecallHit {
        id: id.to_string(),
        drawer: Some(Drawer::new(
            id,
            "fixture body",
            parent_node_id,
            "reduction-candidate-tests",
            1_700_000_000_000,
            "test-model-v1",
        )),
        sources: Vec::new(),
        // The room logic reads no score field, so the locus constructor is a
        // neutral zeroed dense signal.
        score: RecallScoreVector::locus(0.0),
        explanation: Vec::new(),
        span_hit: None,
    }
}

// V1: the parent node is in the map, so the room is the display name. A
// regression that copied the raw `parent_node_id` into `room` would give
// "node-1" here.
#[test]
fn v1_resolved_parent_yields_display_name() {
    let hit = hydrated_hit("d1", "node-1");
    let candidate = ReductionCandidate::from_hit(&hit, 0, &node_names());
    assert_eq!(candidate.room, "Roadmap", "room must be the display name, not the node id");
    assert_eq!(candidate.id, "d1");
    assert_eq!(candidate.coarse_rank, 0);
}

// V2: the parent node is absent from the map, so the room is empty. The lookup
// must miss cleanly and must not fall back to the raw id.
#[test]
fn v2_absent_parent_yields_empty_room() {
    let hit = hydrated_hit("d2", "node-2");
    let candidate = ReductionCandidate::from_hit(&hit, 1, &node_names());
    assert_eq!(candidate.room, "");
    assert_eq!(candidate.id, "d2");
    assert_eq!(candidate.coarse_rank, 1);
}

// V3: an unhydrated hit has no drawer, so there is no parent node to resolve.
// Room and content are both empty.
#[test]
fn v3_unhydrated_hit_yields_empty_room_and_content() {
    let hit = RecallHit {
        id: "d3".to_string(),
        drawer: None,
        sources: Vec::new(),
        score: RecallScoreVector::locus(0.0),
        explanation: Vec::new(),
        span_hit: None,
    };
    let candidate = ReductionCandidate::from_hit(&hit, 2, &node_names());
    assert_eq!(candidate.room, "");
    assert_eq!(candidate.content, "");
    assert_eq!(candidate.id, "d3");
    assert_eq!(candidate.coarse_rank, 2);
}
