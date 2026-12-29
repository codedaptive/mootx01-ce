use std::time::{Duration, UNIX_EPOCH};

use genius_locus_kit::EstateCoordinator;
use locus_kit::adjectives::AdjectiveSensitivity::Normal;
use locus_kit::kg_fact::KGFact;

use super::topology_snapshot_support::{Fixture, NOW};

#[test]
fn governor_background_kg_fact_read() {
    let _guard = super::serial::shared();
    let mut fixture = Fixture::new();
    let drawer = fixture.capture("Wing", "Room", "drawer with a fact", Normal);
    fixture.store.add_kg_fact(&KGFact::new(
        "fact-one".into(), "subject".into(), "relation".into(), "object".into(),
        drawer.id, (NOW * 1000) as i64,
    )).unwrap();

    fixture.governor.set_gc_sweep_cadence_ms(u64::MAX);
    fixture.governor.set_preference_cadence_ms(u64::MAX);
    fixture.governor.set_graph_centrality_cadence_ms(u64::MAX);
    fixture.governor.tick(UNIX_EPOCH + Duration::from_secs(NOW));
    EstateCoordinator::take_foreground_busy_at_kg_fact_read();

    fixture.capture("Wing", "Room", "new drawer", Normal);
    fixture.governor.tick(UNIX_EPOCH + Duration::from_secs(NOW + 1));
    assert_eq!(EstateCoordinator::take_foreground_busy_at_kg_fact_read(), Some(false), "topology read");

    fixture.governor.set_graph_centrality_cadence_ms(0);
    fixture.governor.tick(UNIX_EPOCH + Duration::from_secs(NOW + 2));
    assert_eq!(EstateCoordinator::take_foreground_busy_at_kg_fact_read(), Some(false), "centrality read");
}
