// codechi:test zit
use super::*;

// ── S-249: identity of an identical re-add after erasure ─────────────────────

/// S-249 item 6: a re-added text is recalled with its own text, not the scrubbed text of the
/// old row.
/// No Swift twin by name: covered by `s249ReAddAfterLocalExpungeTakesANewIdentity`.
#[test]
fn s249_re_add_after_local_expunge_is_recalled_with_its_text() {
    let _guard = shared_lock();
    let a = Device::open("s249-recall");
    a.corpus.ingest(TEXT_X, SOURCE_S, T_INGEST).expect("A ingests X");
    a.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("A expunges S");
    a.corpus.ingest(TEXT_X, SOURCE_S, T_REINGEST).expect("A re-ingests X");

    let hits = a.corpus.recall(TEXT_QUERY, 10, T_REINGEST).expect("recall");
    let hit = hits.iter().find(|hit| hit.chunk.source_id == SOURCE_S);
    assert!(hit.is_some(), "S is recalled after the re-add");
    assert_eq!(hit.map(|hit| hit.chunk.text.as_str()), Some(TEXT_X), "the recalled chunk carries the re-added text");
}

/// S-249 item 3: a duplicate ingest of the same text in one incarnation is a no-op, so one live
/// row holds the text.
#[test]
fn s249_counts_follow_the_rows_actually_inserted() {
    let _guard = shared_lock();
    let a = Device::open("s249-duplicate");
    a.corpus.ingest(TEXT_X, SOURCE_S, T_INGEST).expect("A ingests X");
    a.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("A expunges S");
    a.corpus.ingest(TEXT_X, SOURCE_S, T_REINGEST).expect("A re-ingests X");
    a.corpus.ingest(TEXT_X, SOURCE_S, T_REINGEST + 1_000).expect("A re-ingests X again");

    assert_eq!(a.texted_rows(SOURCE_S).len(), 1, "the duplicate re-add adds no row (S-249 item 3)");
}

/// S-249 item 3: after a later erasure the same text gets another identity, distinct from both
/// the original and the first re-add.
/// No Swift twin: Rust-only gate.
#[test]
fn s249_a_later_erasure_frontier_gives_another_identity() {
    let _guard = shared_lock();
    let a = Device::open("s249-later");
    a.corpus.ingest(TEXT_X, SOURCE_S, T_INGEST).expect("A ingests X");
    let original = a.chunk_ids(SOURCE_S);
    a.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("A expunges S");
    a.corpus.ingest(TEXT_X, SOURCE_S, T_REINGEST).expect("A re-ingests X");
    let first = a.texted_rows(SOURCE_S);
    assert_eq!(first.len(), 1, "the first re-add writes one live row");
    let first_id = row_id(&first[0]);
    assert!(!original.contains(&first_id), "the first re-add has a new identity");

    a.corpus.expunge(SOURCE_S, T_EXPUNGE_2).expect("A expunges S again");
    a.corpus.ingest(TEXT_X, SOURCE_S, T_REINGEST_2).expect("A re-ingests X after the second erasure");
    let second = a.texted_rows(SOURCE_S);
    assert_eq!(second.len(), 1, "the second re-add writes one live row");
    let second_id = row_id(&second[0]);
    assert_ne!(second_id, first_id, "a later frontier gives another identity (S-249 item 3)");
    assert!(!original.contains(&second_id), "the second re-add is not the original identity");
}

/// S-249 item 2: the batch ingest path takes the same frontier-named identity as the single
/// ingest.
#[test]
fn s249_batch_re_add_after_expunge_takes_a_new_identity() {
    let _guard = shared_lock();
    let a = Device::open("s249-batch");
    a.corpus.ingest(TEXT_X, SOURCE_S, T_INGEST).expect("A ingests X");
    a.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("A expunges S");
    let frontier = a.erasure_stamp(SOURCE_S).expect("S is erased");
    a.corpus
        .ingest_batch(&[(TEXT_X.to_string(), SOURCE_S.to_string(), T_REINGEST)])
        .expect("A batch re-ingests X");

    let live = a.texted_rows(SOURCE_S);
    assert_eq!(live.len(), 1, "the batch path writes one live row for the re-added text");
    assert_eq!(row_id(&live[0]), frontier_chunk_id(SOURCE_S, TEXT_X, frontier), "the batch re-add is frontier-named");
}

/// guard_: S-249 item 2 keeps the three-field name for a source with no erasure held.
#[test]
fn s249_source_with_no_erasure_keeps_the_three_field_identity() {
    let _guard = shared_lock();
    let a = Device::open("s249-guard");
    a.corpus.ingest(TEXT_X, SOURCE_U, T_INGEST).expect("A ingests X into an unerased source");

    let rows = a.chunk_rows(SOURCE_U);
    assert_eq!(rows.len(), 1, "one chunk for the unerased source");
    assert_eq!(row_id(&rows[0]), plain_chunk_id(SOURCE_U, TEXT_X), "the id is the three-field name");
}
