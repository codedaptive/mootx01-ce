use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use genius_locus_kit::EstateCoordinator;
use locus_kit::frames::TunnelCaptureFrame;

use crate::governor_graph_analytics_support::make_governor;

#[test]
fn centrality_unchanged_estate_does_not_read_kg_facts() {
    let _guard = crate::serial::shared();
    let (mut governor, _, _) = make_governor();
    governor.set_graph_centrality_cadence_ms(0);
    let t0 = UNIX_EPOCH + Duration::from_secs(5_000_000);
    governor.tick(t0);
    EstateCoordinator::take_foreground_busy_at_kg_fact_read();

    assert!(governor.tick(t0 + Duration::from_secs(1)).graph_centrality_fired);
    assert_eq!(EstateCoordinator::take_foreground_busy_at_kg_fact_read(), None);
}

#[test]
fn centrality_tunnel_retirement_recomputes_without_count_change() {
    let _guard = crate::serial::shared();
    let (mut governor, coord, handle) = make_governor();
    governor.set_graph_centrality_cadence_ms(0);
    let tunnel = coord.lock().unwrap().capture_tunnel(
        &handle,
        TunnelCaptureFrame::new("wing", "room", "wing", "room", "related", "test"),
        1_000_000,
    ).unwrap();
    let t0 = UNIX_EPOCH + Duration::from_secs(5_000_000);
    governor.tick(t0);
    let before = Arc::clone(coord.lock().unwrap().graph_cache(&handle).unwrap());
    coord.lock().unwrap().retire_tunnel(&handle, &tunnel.id, "test", 1_001_000).unwrap();

    assert!(governor.tick(t0 + Duration::from_secs(1)).graph_centrality_fired);
    let after = Arc::clone(coord.lock().unwrap().graph_cache(&handle).unwrap());
    assert!(!Arc::ptr_eq(&before, &after), "retiring a tunnel must recompute centrality");
}
