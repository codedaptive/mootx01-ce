// codechi:test zit
#[path = "../recall_trace_queue_tests/support.rs"]
mod support;

use std::sync::Arc;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::recall::RecallOrigin;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use crate::scratch::ScratchDir;

#[test]
fn recall_trace_queue_reopens_and_drains() {
    let scratch = ScratchDir::new("recall-trace-reopen");
    let path = scratch.file("estate.sqlite");
    let store = Arc::new(SqliteDrawerStore::from_path(&path, support::NOW, None, 5.0).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(store.clone(), OwnerCredentials::new("trace-test"), 0, 100).unwrap();
    coord.capture(&handle, CaptureFrame::new("trace drawer", CaptureChannel::Typed,
        "test room", LatticeAnchor::udc("0"), "trace-test", "test-v1"), support::NOW).unwrap();
    let result = coord.recall_scored(&handle, support::request(RecallOrigin::External), support::NOW).unwrap();
    assert_eq!(result.hits.len(), 1);
    assert_eq!(coord.pending_recall_trace_jobs(&handle), 1);
    coord.close(&handle).unwrap();
    drop(coord);
    drop(store);
    let store = Arc::new(SqliteDrawerStore::from_path(&path, support::NOW, None, 5.0).unwrap());
    let mut reopened = EstateCoordinator::new();
    let handle = reopened.open(store, OwnerCredentials::new("trace-test"), 0, 100).unwrap();
    assert_eq!(reopened.count_recall_traces(&handle).unwrap(), 1);
    assert_eq!(reopened.pending_recall_trace_jobs(&handle), 0);
}
