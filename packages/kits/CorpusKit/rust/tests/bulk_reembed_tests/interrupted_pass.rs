// codechi:test zit
use super::*;

#[test]
fn b3_an_interrupted_pass_keeps_old_checkpoints_for_unfinished_records_and_resumes() {
    let (storage, _guard) = scratch();
    let source = BulkSource::new(6);
    let eng = engine(storage.clone(), source.clone());
    eng.set_reembed_chunk_size(2);
    eng.reindex(T1).expect("first pass");

    let reads_before = source.batch_reads.load(Ordering::SeqCst);
    eng.reindex(T2).expect("second pass");
    let reads_per_pass = source.batch_reads.load(Ordering::SeqCst) - reads_before;
    let pass_two = stamps(storage.as_ref(), "corpus_index_state");
    let pass_two_coverage = stamps(storage.as_ref(), "corpus_provider_coverage");
    assert_eq!(pass_two.values().collect::<std::collections::HashSet<_>>().len(), 1,
        "a clean pass stamps every record");

    // Fail from the second chunk's read on: the first chunk finishes, the rest do not.
    source.reads_allowed.store(
        source.batch_reads.load(Ordering::SeqCst) + reads_per_pass - 2, Ordering::SeqCst);
    assert!(eng.reindex(T3).is_err(), "the interrupted pass reports its failure");
    source.reads_allowed.store(usize::MAX, Ordering::SeqCst);

    let mid = stamps(storage.as_ref(), "corpus_index_state");
    let rewritten = mid.iter().filter(|(id, v)| pass_two.get(*id) != Some(*v)).count();
    assert_eq!(rewritten, 2, "only the finished chunk was rewritten");
    assert_eq!(mid.len() - rewritten, 4, "unfinished records keep their old checkpoint");
    let mid_coverage = stamps(storage.as_ref(), "corpus_provider_coverage");
    assert_eq!(
        mid_coverage.iter().filter(|(id, v)| pass_two_coverage.get(*id) != Some(*v)).count(), 2,
        "coverage commits with its chunk's checkpoints");

    eng.reindex(T3).expect("resumed pass");
    let fin = stamps(storage.as_ref(), "corpus_index_state");
    assert_eq!(fin.len(), 6);
    assert_eq!(fin.values().collect::<std::collections::HashSet<_>>().len(), 1,
        "the resumed pass rewrote every record");
    assert_ne!(fin.values().next(), pass_two.values().next());
}
