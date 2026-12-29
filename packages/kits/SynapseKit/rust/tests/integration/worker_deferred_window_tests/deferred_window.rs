//! A worker scheduled or reading before a deferred-index window installs nothing inside it.

use super::*;

#[test]
fn worker_scheduled_before_deferred_window_waits_for_publish() {
    let rig = Rig::new(Backend::InMemory);
    let release = park_worker(&rig);
    rig.store.begin_deferred_index().expect("open deferred window");
    let start = rig.tap.len();
    let tick = tick_receiver(&rig);
    release.wait();
    tick.recv_timeout(Duration::from_secs(10)).expect("worker tick completed");
    let end = rig.tap.len();
    rig.store.set_commit_worker_entry_hold_for_testing(None);
    rig.store.set_commit_worker_tick_probe_for_testing(None);
    assert!(
        !rig.store.resident_snapshot_for_testing().keys.iter().any(|key| key.item_id == "foreign-0"),
        "worker installed foreign-0 during the deferred window"
    );
    assert_eq!(rig.tap.worker_io_between(start, end), 0, "worker read rows during the deferred window");
    rig.store.publish_resident_index().expect("publish deferred window");
    assert_eq!(rig.top(MODEL, 1_710), Some(("foreign-0".to_string(), 0, 0)));
}

/// No Swift twin: Swift's commit worker holds the publication turn from before its
/// committed read through the install (`_installCommittedChanges`, VectorStore+CommittedInstall.swift:32-46),
/// and `beginDeferredIndex` needs that turn (VectorStore+DeferredIndex.swift:34), so a window cannot
/// open between the read and the install there. Rust reads without the state lock.
#[test]
fn worker_read_before_deferred_window_never_installs_inside_it() {
    let rig = Rig::new(Backend::InMemory);
    let release = park_worker(&rig);
    let (opened_tx, opened_rx) = channel();
    let store = rig.store.clone();
    rig.tap.arm_worker_after_commit(Box::new(move || {
        opened_tx.send(store.begin_deferred_index()).expect("signal deferred window result");
    }));
    let tick = tick_receiver(&rig);
    release.wait();
    tick.recv_timeout(Duration::from_secs(10)).expect("worker tick completed");
    opened_rx.recv_timeout(Duration::from_secs(10)).expect("worker opened deferred window")
        .expect("open deferred window");
    rig.store.set_commit_worker_entry_hold_for_testing(None);
    rig.store.set_commit_worker_tick_probe_for_testing(None);
    assert!(
        !rig.store.resident_snapshot_for_testing().keys.iter().any(|key| key.item_id == "foreign-0"),
        "worker installed foreign-0 during the deferred window"
    );
    rig.store.publish_resident_index().expect("publish deferred window");
    assert_eq!(rig.top(MODEL, 1_710), Some(("foreign-0".to_string(), 0, 0)));
}
