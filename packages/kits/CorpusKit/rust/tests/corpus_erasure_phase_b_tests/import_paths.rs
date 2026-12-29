// codechi:test zit
use super::*;

/// S249: serial import on InMemory uses the held frontier for the re-add and counts
/// only canonical inserts.
#[test]
fn s249_serial_import_re_add_takes_the_frontier_name_and_counts_actual_inserts() {
    let _guard = shared_lock();
    let estate = shared_in_memory();
    assert_import_re_add_takes_frontier_identity_and_counts_inserts(&estate, |corpus, now| {
        corpus
            .ingest_batch_import(&[(TEXT_X.to_string(), SOURCE_S.to_string(), now)])
            .expect("serial import re-adds the text");
    });
}

/// S249: sharded SQLite import uses the held frontier and merges canonical-only postings.
#[test]
fn s249_sharded_import_re_add_takes_the_frontier_name_and_counts_actual_inserts() {
    let _guard = shared_lock();
    let estate = shared_sqlite("s249-sharded");
    assert_import_re_add_takes_frontier_identity_and_counts_inserts(&estate, |corpus, now| {
        corpus
            .ingest_batch_import(&[(TEXT_X.to_string(), SOURCE_S.to_string(), now)])
            .expect("sharded import re-adds the text");
    });
}

/// S249: the mounted SQLite ingest queue uses the held frontier when draining a re-add.
#[test]
fn s249_queue_re_add_takes_the_frontier_name_and_counts_actual_inserts() {
    let _guard = shared_lock();
    let estate = shared_sqlite("s249-queue");
    assert_import_re_add_takes_frontier_identity_and_counts_inserts(&estate, |corpus, now| {
        corpus.mount_ingest_queue().expect("mount the ingest queue");
        corpus.enqueue_ingest(TEXT_X, SOURCE_S, now).expect("enqueue the re-add");
        corpus.await_ingest_drain().expect("drain the ingest queue");
    });
}
