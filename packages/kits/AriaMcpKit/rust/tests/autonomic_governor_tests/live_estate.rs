// codechi:test rit
use std::time::{Duration, UNIX_EPOCH};

use super::support::{make_governor, seed_dreaming_queue};

// MARK: - §4 Live estate wiring

/// AG-8: A dreaming tick on a populated estate writes a diary entry to
/// the live store — proves the sinks write through to the real estate
/// and not a throwaway InMemoryDrawerStore.
///
/// Pending-count gate: seed the dreaming queue before the tick so the
/// pending-count gate passes and the dreaming daemon runs (diary entry write).
#[test]
fn ag8_dreaming_fire_writes_diary_entry_to_live_estate() {
    use locus_kit::drawer_store::DrawerStore as LocusDrawerStore;

    let (_scratch, mut governor, registry) = make_governor();
    // Seed the dreaming queue so the v2 pending-count gate passes on this tick.
    // The seed captures 2 drawers and fires one external-origin recall, enqueuing
    // one DreamingItem — pending_count = 1 so the gate opens.
    seed_dreaming_queue(&registry, 1_700_000_000);
    // Tick at a large epoch so the ISO8601 formatter exercises real dates.
    let report = governor.tick(UNIX_EPOCH + Duration::from_secs(1_700_000_000));
    assert!(report.dreaming_fired, "first tick must fire dreaming (pending-count gate seeded)");

    // The dreaming daemon writes exactly one diary entry per cycle.
    // Read it back directly from the live store — this is the proof that
    // the sink writes to the real estate, not a throwaway store.
    let diary = registry
        .default
        .store
        .read_diary("dreaming-daemon", 10)
        .expect("read_diary must succeed on in-memory store");
    assert_eq!(
        diary.len(),
        1,
        "dreaming cycle must write exactly one diary entry to the live store"
    );
    assert_eq!(diary[0].agent_name, "dreaming-daemon");
    assert_eq!(diary[0].topic, "dreaming-cycle");
}
