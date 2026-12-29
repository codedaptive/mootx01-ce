// codechi:test rit
use super::*;
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::Filter;
use std::sync::Arc;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;

#[test]
fn unavailable_strict_rerank_never_exposes_generic_matches() {
    const NOW: i64 = 1_700_000_000;
    let mut coordinator = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coordinator.open(store, OwnerCredentials::new("owner"), 0, 100).unwrap();
    coordinator.capture(&handle, CaptureFrame::new(
        "User: where is the transcript? Assistant: in the archive.",
        CaptureChannel::Typed, "transcripts", LatticeAnchor::udc("004"),
        "aria-v2-test", "test-v1",
    ), NOW).unwrap();

    let output = run(
        &coordinator, &handle, "where is the transcript?",
        Filter::CurrentlyBelieve, NOW, &std::collections::HashMap::new(),
    ).expect("typed unavailable outcome");
    assert!(!output.strict.available);
    assert!(output.matches.is_empty(), "required rerank failure must hide generic order");
}
