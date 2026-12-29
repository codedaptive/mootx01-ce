// codechi:test zit
//! The Rust KGFact group cap constant.
//!
//! Pins `KG_FACT_GROUP_CAP` to 50, matching Swift
//! `GraphCentralityAdjacency.kgFactGroupCap`. The companion
//! `graph_centrality_cap_tests.rs` checks the cap's effect on graph edges
//! and retention of members beyond the cap as nodes. This test checks the
//! public constant independently of that graph-building behaviour.

use neuron_kit::graph_centrality::KG_FACT_GROUP_CAP;

/// The Rust constant must match Swift `GraphCentralityAdjacency.kgFactGroupCap`,
/// which is 50.
#[test]
fn kg_fact_group_cap_is_50_matching_swift() {
    assert_eq!(KG_FACT_GROUP_CAP, 50usize);
}
