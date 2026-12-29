// codechi:test rit
use super::*;

#[test]
fn b1_chunk_size_changes_the_commit_count_not_the_rows() {
    let mut results = Vec::new();
    for chunk in [1usize, 2, 20_000] {
        let (storage, _guard) = scratch();
        // Three records cross the 2-record chunk boundary with one trailing record.
        let eng = engine(storage.clone(), BulkSource::new(3));
        eng.set_reembed_chunk_size(chunk);
        // Every reindex force-trains the trainable slots before the chunked
        // re-embed (`reindex_impl`), so one pass on a fresh estate is the
        // retrain-then-re-embed pass.
        eng.reindex(T1).expect("retrain-then-re-embed pass");
        results.push(derived_rows(storage.as_ref()));
    }
    assert!(!results[0].is_empty());
    assert_eq!(results[0], results[1], "2-record chunks write what 1-record chunks write");
    assert_eq!(results[0], results[2], "one chunk writes what 1-record chunks write");
}

#[test]
fn b2_n_records_commit_per_chunk_and_one_checkpoint() {
    let (storage, _guard) = scratch();
    let counted = Arc::new(CountingStorage {
        inner: storage.clone(),
        reembed_commits: AtomicUsize::new(0),
    });
    let eng = engine(counted.clone(), BulkSource::new(6));
    // The training a reindex runs first commits only basis, counts and
    // reference rows, none of which the counter counts, and the re-embed's
    // bulk-write bracket is the engine's only one, so the first pass on a
    // fresh estate counts its re-embed commits and its checkpoint alone.
    let checkpoints_before = storage.bulk_write_checkpoint_count();
    let commits_before = counted.reembed_commits.load(Ordering::SeqCst);
    eng.set_reembed_chunk_size(6);
    eng.reindex(T1).expect("one-chunk pass");
    let one_chunk = counted.reembed_commits.load(Ordering::SeqCst) - commits_before;
    assert_eq!(storage.bulk_write_checkpoint_count() - checkpoints_before, 1,
        "exactly one checkpoint per pass");

    let commits_before = counted.reembed_commits.load(Ordering::SeqCst);
    eng.set_reembed_chunk_size(2);
    eng.reindex(T1).expect("three-chunk pass");
    let three_chunks = counted.reembed_commits.load(Ordering::SeqCst) - commits_before;
    assert_eq!(storage.bulk_write_checkpoint_count() - checkpoints_before, 2,
        "still exactly one checkpoint per pass");
    assert_eq!(three_chunks - one_chunk, 2,
        "6 records in chunks of 2 add two commits over one chunk of 6");
    assert_eq!(one_chunk, 1);
    assert_eq!(three_chunks, 3);
}
