// codechi:test rit
// An internal scored recall writes no recall traces in any mode; an external
// one writes them only through the central writer.

use std::sync::Arc;

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallScoring, RecallOrigin};
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;

use crate::attached_corpus::register_attached;

use super::support::{cap_frame, make_corpus_for_test, unconfirmed_request, NOW};

#[test]
fn internal_scored_recall_never_inherits_inner_trace_budget() {
    use locus_kit::drawer_store::DrawerStore;
    for mode in [GLKRecallMode::LocusOnly, GLKRecallMode::Hybrid,
                 GLKRecallMode::UnionBest, GLKRecallMode::CorpusOnly,
                 GLKRecallMode::NodeTreeNative] {
        let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
        let mut coord = EstateCoordinator::new();
        let handle = coord.open(store.clone(), OwnerCredentials::new("owner"), 0, 100).unwrap();
        let drawer = coord.capture(&handle, cap_frame("orchard radio calibration", "Lab"), NOW).unwrap();
        let corpus = make_corpus_for_test(&coord, &handle);
        assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
        register_attached(&mut coord, &handle, corpus);
        let mut request = unconfirmed_request(mode, GLKRecallScoring::MatrixAware, 10)
            .with_query_text("orchard radio calibration");
        request.frame.trace_limit = Some(10);
        request.trace_limit = Some(10);
        let result = coord.recall_scored(&handle, request.clone(), NOW + 1).unwrap();
        assert!(!result.hits.is_empty(), "{mode:?}");
        assert_eq!(store.count_recall_traces().unwrap(), 0, "internal {mode:?}");
        request.origin = RecallOrigin::External;
        let result = coord.recall_scored(&handle, request, NOW + 2).unwrap();
        assert_eq!(coord.count_recall_traces(&handle).unwrap(), result.hits.len().min(10),
            "external traces come only from the central writer for {mode:?}");
    }
}

/// Twin of the Swift readback on the external trace row's `recalledAt`: an
/// external recall stamps its trace rows with the instant the caller passed.
#[test]
fn external_recall_stamps_trace_rows_with_the_passed_instant() {
    // 2024-03-05T06:26:40.250Z, the instant the Swift twin passes.
    const RECALL_AT: i64 = 1_709_620_000_250;
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(store.clone(), OwnerCredentials::new("owner"), 0, 100).unwrap();
    let drawer = coord.capture(&handle, cap_frame("orchard radio calibration", "Lab"), NOW).unwrap();
    let corpus = make_corpus_for_test(&coord, &handle);
    assert!(corpus.index_content(&drawer.id, NOW).expect("index"), "captured drawer must index");
    register_attached(&mut coord, &handle, corpus);
    let mut request = unconfirmed_request(GLKRecallMode::LocusOnly, GLKRecallScoring::MatrixAware, 10)
        .with_query_text("orchard radio calibration");
    request.frame.trace_limit = Some(10);
    request.trace_limit = Some(10);
    request.origin = RecallOrigin::External;
    coord.recall_scored(&handle, request, RECALL_AT).unwrap();
    let rows: Vec<_> = coord
        .recent_recall_traces(&handle, "2024-03-05T06:26:40.000Z", "2024-03-05T06:26:41.000Z")
        .unwrap()
        .into_iter()
        .filter(|row| row.target == drawer.id)
        .collect();
    assert!(!rows.is_empty(), "the external recall must trace the captured drawer");
    for row in rows {
        assert_eq!(row.recalled_at, "2024-03-05T06:26:40.250Z");
    }
}
