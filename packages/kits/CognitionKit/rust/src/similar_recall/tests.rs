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

/// With no corpus engine registered, the dense lane has no candidates and the
/// recipe returns no matches. The LSA lane is not trained inside a unit test, so
/// ranked-first output is covered by the conformance suite.
#[test]
fn no_registered_corpus_returns_no_matches() {
    const NOW: i64 = 1_700_000_000;
    let mut coordinator = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coordinator.open(store, OwnerCredentials::new("owner"), 0, 100).unwrap();
    coordinator.capture(&handle, CaptureFrame::new(
        "the api timeout is 30 seconds",
        CaptureChannel::Typed, "notes", LatticeAnchor::udc("004"),
        "aria-v2-test", "test-v1",
    ), NOW).unwrap();
    coordinator.capture(&handle, CaptureFrame::new(
        "grocery list apples and oranges",
        CaptureChannel::Typed, "notes", LatticeAnchor::udc("004"),
        "aria-v2-test", "test-v1",
    ), NOW).unwrap();

    let output = run(
        &coordinator, &handle, "how long before the api gives up?", 5,
        Filter::CurrentlyBelieve, NOW, &std::collections::HashMap::new(),
    ).expect("empty path is a typed outcome");
    assert!(output.matches.is_empty(), "no engine means no paraphrase candidates");
}
