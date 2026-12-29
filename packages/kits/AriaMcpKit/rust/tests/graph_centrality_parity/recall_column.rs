// codechi:test rit
//! After a governor tick, recall reads a live `graph` column.

use std::time::UNIX_EPOCH;

use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
};
use locus_kit::filter::{Filter, RecallFrame};

use super::support::{build_star, NOW};
use crate::hermetic_governor::hermetic_governor;

// ── End-to-end: the recall column is populated (proves registration) ──────────

/// After the producer tick scans a star estate, a unionBest+matrixAware recall
/// reads a NON-ZERO `graph` column for the hub drawer. This proves the duty
/// registers the cache on the coordinator (the recall path reads
/// `graph_cache(handle)`).
#[test]
fn recall_reads_live_graph_column() {
    let registry = EstateRegistry::new_inmemory();
    let (hub, _) = build_star(&registry, 4);

    // Drive the producer via a governor tick (cadence 0 → fires now).
    let (_scratch, mut governor) = hermetic_governor(&registry);
    governor.set_graph_centrality_cadence_ms(0);
    let report = governor.tick(UNIX_EPOCH);
    assert!(report.graph_centrality_fired, "producer must fire");

    // The producer registered the cache on the shared coordinator — recall it.
    let coord = registry.coord.lock().unwrap();
    let h = &registry.default.handle;
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::MatrixAware,
        50,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    );
    let result = coord.recall_scored(h, req, NOW + 10_000).expect("recall");

    let hub_hit = result
        .hits
        .iter()
        .find(|hit| hit.id == hub)
        .expect("the hub drawer must be recalled");
    assert!(
        hub_hit.score.graph > 0.0,
        "the graph column must be live (non-zero) for the hub after the producer ran"
    );
}
