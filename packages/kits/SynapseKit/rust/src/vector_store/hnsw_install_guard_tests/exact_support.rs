//! Shared setup of the exact-build gates (6 and 7).

use super::*;

// ── Gates 6 and 7: the exact float-index build ───────────────────

/// An HNSW threshold no query in gates 6 and 7 reaches, so every query takes
/// the exact float index under any metric.
pub(super) const EXACT_THRESHOLD: u32 = 1_000;

/// How long one side of a gate's interleave waits for the other before the
/// gate fails instead of hanging.
pub(super) const INTERLEAVE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

/// Seed `COUNT` float rows under `EXACT_THRESHOLD`, with no rebuild and no
/// query, so no exact index is resident yet.
pub(super) fn seed_exact() -> (tempfile::TempDir, VectorStore, std::collections::HashMap<String, Vec<f32>>) {
    let (scratch, store, vectors) = seed_corpus(EXACT_THRESHOLD);
    assert!(!store.float_index_resident(MODEL), "setup: no query has built the exact index yet");
    (scratch, store, vectors)
}

/// A delete between the exact build's table read and its install, then a
/// query under `metric`: the deleted row is not served.
///
/// The deleter begins its durable mutation before the build and parks at the
/// `DeleteBegun` seam, with no state lock held. The exact-build hook releases
/// it after the table read and waits for the table delete to commit. The
/// deleter's resident forget waits for the build to install and release the
/// state lock; the deleter joins before the asserting query.
pub(super) fn assert_exact_build_drops_interleaved_delete(metric: FloatMetric, context: &str) {
    let (_scratch, store, vectors) = seed_exact();
    let (begun, delete_begun) = std::sync::mpsc::channel::<()>();
    let (go, build_reached_install) = std::sync::mpsc::channel::<()>();
    store.arm_write_mirror_interleave(WriteMirrorSite::DeleteBegun, move |_| {
        begun.send(()).expect("signal the begun delete");
        build_reached_install.recv_timeout(INTERLEAVE_TIMEOUT)
            .expect("the exact build must run the interleave");
    });
    store.arm_hnsw_install_interleave(HnswInstallSite::ExactBuild, move |s| {
        go.send(()).expect("signal the interleaved delete");
        let row = row_predicate("item-7", 0, MODEL);
        let deadline = std::time::Instant::now() + INTERLEAVE_TIMEOUT;
        while s.storage.row_store().count("vectors", Some(&row)).expect("count the deleted row") != 0 {
            assert!(std::time::Instant::now() < deadline, "the interleaved delete did not commit its row");
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    });
    let store_ref = &store;
    std::thread::scope(|scope| {
        let deleter = scope.spawn(move || {
            store_ref.delete_and_tombstone("item-7", 0, MODEL).expect("interleaved delete");
        });
        delete_begun.recv_timeout(INTERLEAVE_TIMEOUT).expect("the delete must reach its begun seam");
        // The first query runs the build and its interleaved delete.
        store_ref.find_nearest_float(&vectors["item-0"], MODEL, 5, metric).expect("first query");
        deleter.join().expect("join the interleaved delete");
    });

    let hits = store.find_nearest_float(&vectors["item-7"], MODEL, COUNT, metric).expect("query");
    assert!(!hits.is_empty(), "{context}: the live rows must still answer");
    assert!(!hits.iter().any(|h| h.item_id == "item-7"),
        "the row deleted before the install must not be served; got {:?}", ids(&hits));
    assert!(store.float_index_resident(MODEL), "{context}: the next query must build the exact index");
}
