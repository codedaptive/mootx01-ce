use std::sync::Arc;

use locus_kit::{adjectives::AdjectiveSensitivity, drawer_operational::CaptureChannel,
    drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials}, frames::CaptureFrame};

use super::{run_facts_backfill, write_facts_backfill, FactsBackfillWork};
use crate::EstateCoordinator;

#[test]
fn facts_backfill_skips_a_drawer_tombstoned_during_the_run() {
    let now = 1_700_000_000_000;
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(now, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(store, OwnerCredentials::new("facts-tombstone"), 0, 100).unwrap();
    let ids: Vec<_> = ["Sanjay loves painting in Brazil.", "Priya reviewed the Geneva contract."]
        .into_iter().map(|text| coord.capture(&handle, CaptureFrame::new(text, CaptureChannel::Typed,
            "facts-tombstone", LatticeAnchor::udc("000"), "test", "test-v1"), now).unwrap().id).collect();
    let estate = coord.estate_for(&handle).unwrap().clone();
    for id in &ids { estate.set_ssc_facts_at(id, None, now + 1).unwrap(); }
    let work = FactsBackfillWork { estate: estate.clone(), after: None, page_size: 100, now_ms: now + 3 };
    let ran = run_facts_backfill(&work, &coord.foreground_gate()).unwrap();
    assert_eq!(ran.facts.len(), 2);
    let outcome = coord.expunge(&handle, &ids[0], "test", true, now + 2, AdjectiveSensitivity::Elevated, false).unwrap();
    assert_eq!(outcome.tombstoned_count, 1);
    assert_eq!(write_facts_backfill(&estate, &ran).unwrap(), 1);
    assert!(estate.drawer_by_id(&ids[0]).unwrap().unwrap().ssc_facts.is_none());
    assert!(estate.drawer_by_id(&ids[1]).unwrap().unwrap().ssc_facts.is_some());
}
