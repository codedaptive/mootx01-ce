// codechi:test rit
//! The graph-centrality duty's cadence on the governor tick.

use std::time::{Duration, UNIX_EPOCH};

use aria_mcp::estate_registry::EstateRegistry;

use crate::hermetic_governor::hermetic_governor;

// ── Cadence ─────────────────────────────────────────────────────────────────────

/// The producer fires on the first tick (last-fired marker is None).
#[test]
fn fires_on_first_tick() {
    let registry = EstateRegistry::new_inmemory();
    let (_scratch, mut governor) = hermetic_governor(&registry);
    governor.set_graph_centrality_cadence_ms(0); // every tick
    let report = governor.tick(UNIX_EPOCH);
    assert!(report.graph_centrality_fired, "must fire on the first tick");
}

/// The producer respects its cadence: first fires, before-interval skips,
/// at-boundary fires. Default cadence is 600 s (10 min).
#[test]
fn respects_cadence() {
    let registry = EstateRegistry::new_inmemory();
    let (_scratch, mut governor) = hermetic_governor(&registry);
    let first = governor.tick(UNIX_EPOCH);
    assert!(first.graph_centrality_fired, "first tick fires");
    let early = governor.tick(UNIX_EPOCH + Duration::from_secs(1));
    assert!(!early.graph_centrality_fired, "1 s < 600 s → skip");
    let due = governor.tick(UNIX_EPOCH + Duration::from_secs(600));
    assert!(due.graph_centrality_fired, "600 s elapsed → fires");
}
