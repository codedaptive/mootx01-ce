// codechi:test rit
use super::*;

/// S-249 and S-250 over a live clock, in two parts. Normal F: S holds no chunk and its held fact F
/// is above the clock; an expunge at an instant below F mints a new immutable fact above F and
/// leaves F's row unchanged. True top (the S248 e6 packed maximum, held for S): the same expunge
/// must refuse with CounterExhausted and write nothing durable, and later allocations and a reopen
/// refuse too. Both parts are checked before the test reports, so one part never hides the other.
#[test]
fn expunge_advances_beyond_live_held_fact_without_chunks() {
    let _guard = shared_lock();
    let mut violations = Vec::new();

    let a = Device::open("expunge-live-held");
    a.corpus.ingest(TEXT_T_PADDED, SOURCE_T, T_INGEST).expect("seed the live chunk clock with a filler text");
    let frontier = HLC::new(T_EXPUNGE, 0, 1);
    CorpusErasureStore::new(Arc::clone(&a.storage))
        .record_erasure(SOURCE_S, frontier)
        .expect("record the higher held fact");
    assert!(a.chunk_rows(SOURCE_S).is_empty(), "precondition: S holds no chunk");

    a.corpus.expunge(SOURCE_S, T_INGEST).expect("expunge S at an instant below the held fact");
    let rows = a.erasure_rows(SOURCE_S);
    if rows.len() != 2 {
        violations.push(format!("normal F: the expunge should add one immutable fact, found {} rows", rows.len()));
    }
    let held = rows.iter().find(|row| stamp_of(row) == frontier);
    if held.map(row_id) != Some(erasure_uuid(SOURCE_S, frontier)) {
        violations.push("normal F: the held fact lost its key or its stamp".to_string());
    }
    let folded = a.erasure_stamp(SOURCE_S);
    if folded.is_none_or(|stamp| stamp <= frontier) {
        violations.push(format!("normal F: the expunge minted nothing above the held frontier: {folded:?}"));
    }

    let top = Device::open("expunge-true-top");
    top.corpus.ingest(TEXT_T_PADDED, SOURCE_T, T_INGEST).expect("seed the live chunk clock with a filler text");
    let (_, terminal, _) = terminal_fact();
    CorpusErasureStore::new(Arc::clone(&top.storage))
        .record_erasure(SOURCE_S, terminal)
        .expect("record the true-top fact");
    let facts = format!("{:?}", top.erasure_rows(SOURCE_S));
    let chunks = format!("{:?}", top.chunk_rows(SOURCE_S));
    let refused = top.corpus.expunge(SOURCE_S, T_INGEST);
    if !matches!(refused, Err(CorpusKitError::CounterExhausted)) {
        violations.push(format!("true top: the expunge must refuse with CounterExhausted: {refused:?}"));
    }
    if format!("{:?}", top.erasure_rows(SOURCE_S)) != facts {
        violations.push("true top: the refused expunge changed the held fact rows".to_string());
    }
    if format!("{:?}", top.chunk_rows(SOURCE_S)) != chunks {
        violations.push("true top: the refused expunge changed the chunk rows".to_string());
    }
    let later = top.corpus.ingest(TEXT_Y, SOURCE_U, T_LATER);
    if !matches!(later, Err(CorpusKitError::CounterExhausted)) {
        violations.push(format!("true top: a later allocation must refuse with CounterExhausted: {later:?}"));
    }
    let reopened = top.reopen();
    let again = reopened.corpus.ingest(TEXT_Y, SOURCE_U, T_LATER);
    if !matches!(again, Err(CorpusKitError::CounterExhausted)) {
        violations.push(format!("true top: the refusal must survive a reopen: {again:?}"));
    }

    assert!(violations.is_empty(), "the expunge advances beyond every held fact:\n{}", violations.join("\n"));
}
