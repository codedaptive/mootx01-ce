// codechi:test rit
//! KGFact subject-group cap in the centrality graph.
//!
//! Both ports cap each KGFact subject group at 50, matching Swift
//! `GraphCentralityAdjacency.kgFactGroupCap` in `GraphCentralityProducer.swift`.
//! The group keeps its first 50 members in ascending id order, and the
//! members beyond the cap still appear as nodes. `build_centrality_graph`
//! therefore emits 1 225 clique edges for both 51- and 60-member groups.
//!
//! The vectors below are the Swift ones from `GraphCentralityCapTests.swift`.
//! Ids are zero-padded (`d00`..`d59`), so lexicographic order equals numeric
//! order and the first 50 members are `d00`..`d49`.
//!
//! The constant's own value is pinned in `graph_centrality_cap_constant_tests.rs`.
//! That test checks the public constant independently; these vectors pin
//! graph construction at and beyond the cap.

use std::collections::HashSet;

use locus_kit::drawer::Drawer;
use locus_kit::kg_fact::KGFact;
use neuron_kit::graph_centrality::build_centrality_graph;

/// Swift `GraphCentralityAdjacency.kgFactGroupCap`, the value these vectors pin.
const SWIFT_KG_FACT_GROUP_CAP: usize = 50;

/// A live drawer with the given id. Only `id` and `tombstoned_at` (None) reach
/// the centrality graph, so the other fields take fixed fixture values.
fn live_drawer(id: &str) -> Drawer {
    Drawer::new(id, "content", "room-1", "agent", 1_700_000_000_000, "model-v1")
}

/// A KGFact linking `drawer_id` to `subject`. Each fact id is unique.
fn fact(index: usize, subject: &str, drawer_id: &str) -> KGFact {
    KGFact::new(
        format!("fact-{index:03}"),
        subject.to_string(),
        "relates-to".to_string(),
        "object".to_string(),
        drawer_id.to_string(),
        1_700_000_000_000,
    )
}

/// `n` live drawers `d00`..`d{n-1}`, all sharing one subject through their facts.
fn one_subject_fixture(n: usize, subject: &str) -> (Vec<Drawer>, Vec<KGFact>) {
    let drawers: Vec<Drawer> = (0..n).map(|i| live_drawer(&format!("d{i:02}"))).collect();
    let facts: Vec<KGFact> = drawers
        .iter()
        .enumerate()
        .map(|(i, d)| fact(i, subject, &d.id))
        .collect();
    (drawers, facts)
}

/// Pins the cap's effect on a 51-member group: the uncapped count is
/// 51*50/2 = 1 275, and the capped count is 50*49/2 = 1 225. All 51 drawers
/// remain nodes, and the edge set uses only the first 50 members.
#[test]
fn kg_group_of_51_is_capped_to_1225_edges() {
    let (drawers, facts) = one_subject_fixture(51, "generic-subject");

    let graph = build_centrality_graph(&drawers, &[], &facts);

    assert_eq!(graph.node_ids.len(), 51, "all 51 live drawers stay as nodes");
    assert_eq!(
        graph.edges.len(),
        SWIFT_KG_FACT_GROUP_CAP * (SWIFT_KG_FACT_GROUP_CAP - 1) / 2,
        "a 51-member subject group must emit the capped 1225 pairs, not the uncapped 1275"
    );
}

/// Vector from the Swift `kgFactGroupCap` test: 60 members in one subject. The
/// edges must be exactly the 1 225 pairs among `d00`..`d49`, and `d50`..`d59`
/// must not appear in any edge.
#[test]
fn kg_group_of_60_keeps_first_50_members_and_all_60_nodes() {
    let (drawers, facts) = one_subject_fixture(60, "generic-subject");

    let graph = build_centrality_graph(&drawers, &[], &facts);

    assert_eq!(graph.node_ids.len(), 60, "every live drawer, including d50..d59, is a node");
    for id in ["d50", "d55", "d59"] {
        assert!(graph.node_ids.iter().any(|n| n == id), "{id} must remain a node");
    }

    let kept: HashSet<String> = (0..SWIFT_KG_FACT_GROUP_CAP)
        .map(|i| format!("d{i:02}"))
        .collect();
    assert_eq!(
        graph.edges.len(),
        SWIFT_KG_FACT_GROUP_CAP * (SWIFT_KG_FACT_GROUP_CAP - 1) / 2,
        "60 members must emit the capped 1225 pairs, not the uncapped 1770"
    );
    for (a, b) in &graph.edges {
        assert!(
            kept.contains(a) && kept.contains(b),
            "edge ({a}, {b}) touches a member beyond the first {SWIFT_KG_FACT_GROUP_CAP}"
        );
    }
}

/// Boundary: exactly 50 members is not truncated. The cap is an upper bound,
/// so all 50*49/2 = 1 225 pairs are emitted, including the pair `d00`–`d49`
/// that the cap keeps.
#[test]
fn kg_group_of_exactly_50_is_not_truncated() {
    let (drawers, facts) = one_subject_fixture(SWIFT_KG_FACT_GROUP_CAP, "boundary-subject");

    let graph = build_centrality_graph(&drawers, &[], &facts);

    assert_eq!(
        graph.edges.len(),
        SWIFT_KG_FACT_GROUP_CAP * (SWIFT_KG_FACT_GROUP_CAP - 1) / 2,
        "exactly {SWIFT_KG_FACT_GROUP_CAP} members must emit every pair"
    );
    let has_last_pair = graph
        .edges
        .iter()
        .any(|(a, b)| (a == "d00" && b == "d49") || (a == "d49" && b == "d00"));
    assert!(has_last_pair, "the pair d00-d49 must be present at the boundary");
}
