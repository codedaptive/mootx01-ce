// codechi:test rit
// Frozen handles keep fact checkpoints transient and skip the durable-queue
// check.

use super::{stamp, stream, work_id};
use crate::{coordinator::EstateCoordinator, test_scratch::ScratchDir};
use locus_kit::{
    drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,
    drawer_store_sqlite::SqliteDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
};
use persistence_kit::BackendConfiguration;
use std::{path::PathBuf, sync::Arc};

#[test]
fn frozen_fact_checkpoints_are_transient_and_skip_the_durable_check() {
    const NOW: i64 = 1_720_000_000_000;
    let scratch = ScratchDir::new("frozen-fact-checkpoints");
    let path = scratch.file("estate.sqlite");
    let sibling = {
        let store = Arc::new(SqliteDrawerStore::from_path(&path, NOW, None, 5.0).unwrap());
        let sibling = match store.storage().unwrap().configuration()
            .queue_sibling("queue.sqlite").unwrap().backend {
            BackendConfiguration::Sqlite { path, .. } => path,
            _ => panic!("SQLite estate must have a SQLite queue sibling"),
        };
        let mut coordinator = EstateCoordinator::new();
        let handle = coordinator.open(
            store, OwnerCredentials::new("frozen-checkpoints-owner"), 0, 100,
        ).unwrap();
        coordinator.capture(&handle, CaptureFrame::new(
            "A frozen estate keeps checkpoints in memory.",
            CaptureChannel::Typed, "facts", LatticeAnchor::udc("0"),
            "frozen-checkpoints-test", "test-v1",
        ), NOW).unwrap();
        coordinator.close(&handle).unwrap();
        sibling
    };
    for suffix in ["", "-wal", "-shm"] {
        let file = PathBuf::from(format!("{sibling}{suffix}"));
        if file.exists() {
            std::fs::remove_file(file).unwrap();
        }
    }

    let store = Arc::new(SqliteDrawerStore::from_path(&path, NOW, None, 5.0).unwrap());
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open_with_policy(
        store, OwnerCredentials::new("frozen-checkpoints-owner"), 0, 100, false, true,
    ).unwrap();
    let checkpoints = coordinator.fact_checkpoints(&handle)
        .expect("frozen checkpoints skip the durable-queue requirement");
    assert!(!checkpoints.is_persistent());
    let id = work_id("frozen-source");
    let stream = stream();
    let payload = b"frozen checkpoint";
    assert!(checkpoints.compare_and_swap(&id, &stream, None, payload, stamp(NOW)).unwrap());
    assert_eq!(checkpoints.read(&id, &stream).unwrap().as_deref(), Some(payload.as_slice()));
    drop(checkpoints);
    assert_eq!(coordinator.fact_checkpoints(&handle).unwrap()
        .read(&id, &stream).unwrap().as_deref(), Some(payload.as_slice()),
        "checkpoint calls share the queue cached for the frozen handle");
    for suffix in ["", "-wal", "-shm"] {
        assert!(!PathBuf::from(format!("{sibling}{suffix}")).exists(),
            "frozen checkpoints must not create queue sibling files");
    }
    coordinator.close(&handle).unwrap();
}
