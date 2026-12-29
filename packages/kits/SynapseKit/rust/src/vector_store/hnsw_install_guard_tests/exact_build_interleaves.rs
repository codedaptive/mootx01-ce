// codechi:test zit
//! Install-guard tests: gates 6 and 7, the exact float-index build.

use super::*;

/// Gate 6a: a delete between the exact build's table read and its install is
/// not served below the HNSW threshold.
#[test]
fn exact_build_drops_interleaved_delete() {
    assert_exact_build_drops_interleaved_delete(FloatMetric::Cosine, "gate 6a");
}

/// Gate 6b: a delete between the exact build's table read and its install is
/// not served under L2.
#[test]
fn exact_build_drops_interleaved_delete_under_l2() {
    assert_exact_build_drops_interleaved_delete(FloatMetric::L2, "gate 6b");
}

/// Gate 7: a write between the exact build's table read and its install is
/// served below the HNSW threshold.
///
/// `add_payload` routes its write under the state lock before it commits, so
/// it cannot start inside the build, which holds the lock from its read to
/// its install. The interleave runs a real `add_payload` on a scoped thread
/// and holds it at the write-mirror seam's `Routed` site, after the routing
/// and before the commit, until the build's hook releases it. The hook then
/// waits until the row is in the table. The write's locked half (its mirror)
/// waits on the build, runs once the build has installed, and adds the row to
/// the installed index. The thread is joined before the asserting query. A
/// build that let the lock go between its read and its install would let the
/// mirror run first, find no index, and then install an index without the
/// row, so the row would not be served.
#[test]
fn exact_build_keeps_interleaved_write() {
    const WRITTEN: &str = "written-during-exact-build";
    let (_scratch, store, vectors) = seed_exact();
    let x = fresh_vector();
    let payload = VectorPayload::from_f32(&x);
    let (routed, write_routed) = std::sync::mpsc::channel::<()>();
    let (go, build_reached_install) = std::sync::mpsc::channel::<()>();
    store.arm_write_mirror_interleave(WriteMirrorSite::Routed, move |_| {
        routed.send(()).expect("signal the routed write");
        build_reached_install.recv_timeout(INTERLEAVE_TIMEOUT)
            .expect("the exact build must run the interleave");
    });
    store.arm_hnsw_install_interleave(HnswInstallSite::ExactBuild, move |s| {
        go.send(()).expect("release the interleaved write");
        let row = row_predicate(WRITTEN, 0, MODEL);
        let deadline = std::time::Instant::now() + INTERLEAVE_TIMEOUT;
        while s.storage.row_store().count("vectors", Some(&row)).expect("count the written row") == 0 {
            assert!(std::time::Instant::now() < deadline, "the interleaved write did not commit its row");
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    });
    let store_ref = &store;
    std::thread::scope(|scope| {
        let writer = scope.spawn(move || {
            store_ref.add_payload(WRITTEN, 0, &payload, MODEL, "1", FILED_AT).expect("interleaved write");
        });
        write_routed.recv_timeout(INTERLEAVE_TIMEOUT).expect("the write must reach its routed seam");
        // The first query runs the build and the interleaved write's commit.
        store_ref.find_nearest_float(&vectors["item-0"], MODEL, 5, FloatMetric::Cosine).expect("first query");
        writer.join().expect("join the interleaved write");
    });

    let hits = store.find_nearest_float(&x, MODEL, 5, FloatMetric::Cosine).expect("query");
    assert_eq!(hits.first().map(|h| h.item_id.as_str()), Some(WRITTEN),
        "the write committed before the install must be the top hit of its own vector; got {:?}", ids(&hits));
    assert!(store.float_index_resident(MODEL), "gate 7: the exact index must answer the query");
}
