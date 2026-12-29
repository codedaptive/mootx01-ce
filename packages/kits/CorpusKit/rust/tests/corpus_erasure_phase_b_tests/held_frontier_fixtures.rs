// Held-frontier re-add checks: the per-route violation readers and import-path fixtures the
// held_frontier_allocations and import_paths tests share.
// Past 150 lines: the fixtures the held_frontier_allocations and import_paths tests share; one setup file keeps them in one place.
use super::*;

/// Seed the live chunk clock with one filler ingest, then record the held frontier of SOURCE_S
/// through the public erasure store. The record itself raises no chunk clock. A failure is named
/// after `route`, so the other routes still report their own violations.
pub(crate) fn seed_live_clock_and_record(route: &str, corpus: &Corpus, storage: &Arc<dyn Storage>, frontier: HLC) -> Result<(), String> {
    corpus.ingest(TEXT_T_PADDED, SOURCE_T, T_INGEST).map_err(|e| format!("{route}: the filler ingest failed: {e:?}"))?;
    CorpusErasureStore::new(Arc::clone(storage))
        .record_erasure(SOURCE_S, frontier)
        .map(|_| ())
        .map_err(|e| format!("{route}: recording the held frontier failed: {e:?}"))
}

/// The chunk rows of `source_id` on `storage` that still hold text.
pub(crate) fn texted_on(storage: &Arc<dyn Storage>, source_id: &str) -> Vec<Row> {
    chunk_rows_on(storage, source_id).into_iter().filter(|row| !row_text(row).is_empty()).collect()
}

/// The violations of one route's live re-add of `TEXT_X` into `SOURCE_S` at an instant below
/// `frontier`: exactly one live row, stamped above the frontier and named by the frontier.
pub(crate) fn live_readd_violations(route: &str, live: &[Row], frontier: HLC) -> Vec<String> {
    let [row] = live else {
        return vec![format!("{route}: expected one live row for the re-added text, found {}", live.len())];
    };
    let mut violations = Vec::new();
    let stamp = stamp_of(row);
    if stamp <= frontier {
        violations.push(format!("{route}: the live re-add is stamped {stamp:?}, not above the held frontier {frontier:?}"));
    }
    if row_id(row) != frontier_chunk_id(SOURCE_S, TEXT_X, frontier) {
        violations.push(format!("{route}: the live re-add is not named by the held frontier"));
    }
    violations
}

pub(crate) fn direct_readd_violations(frontier: HLC) -> Result<Vec<String>, String> {
    let device = Device::open("held-direct");
    seed_live_clock_and_record("direct ingest", &device.corpus, &device.storage, frontier)?;
    device
        .corpus
        .ingest(TEXT_X, SOURCE_S, T_INGEST)
        .map_err(|e| format!("direct ingest: the re-add failed: {e:?}"))?;
    Ok(live_readd_violations("direct ingest", &texted_on(&device.storage, SOURCE_S), frontier))
}

pub(crate) fn batch_readd_violations(frontier: HLC) -> Result<Vec<String>, String> {
    let device = Device::open("held-batch");
    seed_live_clock_and_record("batch ingest", &device.corpus, &device.storage, frontier)?;
    device
        .corpus
        .ingest_batch(&[(TEXT_X.to_string(), SOURCE_S.to_string(), T_INGEST)])
        .map_err(|e| format!("batch ingest: the re-add failed: {e:?}"))?;
    Ok(live_readd_violations("batch ingest", &texted_on(&device.storage, SOURCE_S), frontier))
}

pub(crate) fn serial_readd_violations(frontier: HLC) -> Result<Vec<String>, String> {
    let estate = shared_in_memory();
    seed_live_clock_and_record("serial import (in-memory estate)", &estate.corpus, &estate.storage, frontier)?;
    estate
        .corpus
        .ingest_batch_import(&[(TEXT_X.to_string(), SOURCE_S.to_string(), T_INGEST)])
        .map_err(|e| format!("serial import (in-memory estate): the re-add failed: {e:?}"))?;
    Ok(live_readd_violations("serial import (in-memory estate)", &texted_on(&estate.storage, SOURCE_S), frontier))
}

pub(crate) fn sharded_readd_violations(frontier: HLC) -> Result<Vec<String>, String> {
    const ROUTE: &str = "sharded import (SQLite shards)";
    let estate = shared_sqlite("held-sharded");
    seed_live_clock_and_record(ROUTE, &estate.corpus, &estate.storage, frontier)?;
    // Record an unrelated terminal fact after seeding, without receipt's clock raise. The import
    // sees it in its snapshot but must not newly raise the clock to it. This does not override an
    // existing terminal clock floor; an unexpected refusal here is a named route violation.
    let (_, terminal, _) = terminal_fact();
    CorpusErasureStore::new(Arc::clone(&estate.storage))
        .record_erasure(SOURCE_U, terminal)
        .map_err(|e| format!("{ROUTE}: holding the unrelated terminal fact failed: {e:?}"))?;
    estate
        .corpus
        .ingest_batch_import(&[(TEXT_X.to_string(), SOURCE_S.to_string(), T_INGEST)])
        .map_err(|e| format!("{ROUTE}: the re-add import failed: {e:?}"))?;
    Ok(live_readd_violations(ROUTE, &texted_on(&estate.storage, SOURCE_S), frontier))
}

pub(crate) fn queue_readd_violations(frontier: HLC) -> Result<Vec<String>, String> {
    let estate = shared_sqlite("held-queue");
    seed_live_clock_and_record("queue encode", &estate.corpus, &estate.storage, frontier)?;
    estate.corpus.mount_ingest_queue().map_err(|e| format!("queue encode: mounting the queue failed: {e:?}"))?;
    estate
        .corpus
        .enqueue_ingest(TEXT_X, SOURCE_S, T_INGEST)
        .map_err(|e| format!("queue encode: the enqueue failed: {e:?}"))?;
    estate.corpus.await_ingest_drain().map_err(|e| format!("queue encode: the drain failed: {e:?}"))?;
    Ok(live_readd_violations("queue encode", &texted_on(&estate.storage, SOURCE_S), frontier))
}

/// The import-queue route. The waiting is on the target chunk's public insert event, subscribed
/// before the enqueue, so the wait proves this job's claim and commit. The queue is then stopped
/// through the public `drop_ingest_queue`, which joins both workers, on every path: a missing commit
/// or a failed enqueue is a named violation, never a panic. This proves this job's import dispatch;
/// it does not prove a general import drain or a terminal reply barrier.
pub(crate) fn import_queue_readd_violations(frontier: HLC) -> Result<Vec<String>, String> {
    const ROUTE: &str = "queue import";
    let estate = shared_sqlite("held-import-queue");
    seed_live_clock_and_record(ROUTE, &estate.corpus, &estate.storage, frontier)?;
    let target = frontier_chunk_id(SOURCE_S, TEXT_X, frontier);
    let inserts = estate
        .storage
        .observer()
        .observe("chunks", BTreeSet::from([StorageEvent::Insert]))
        .map_err(|e| format!("{ROUTE}: subscribing to the chunk inserts failed: {e:?}"))?;
    let outcome = estate
        .corpus
        .enqueue_ingest_batch_import(&[(TEXT_X.to_string(), SOURCE_S.to_string(), T_INGEST)])
        .map_err(|e| format!("{ROUTE}: the enqueue failed: {e:?}"))
        .and_then(|()| await_insert(&inserts, target).map_err(|e| format!("{ROUTE}: {e}")));
    // Stopped after the wait and before any row is read. Both workers are joined here whatever
    // the outcome, so no worker outlives the route and no storage or fixture lock is held.
    estate.corpus.drop_ingest_queue();
    outcome?;
    Ok(live_readd_violations(ROUTE, &texted_on(&estate.storage, SOURCE_S), frontier))
}

/// Wait for the insert of `target` on the observed chunks table, for at most 5 seconds.
pub(crate) fn await_insert(inserts: &Receiver<TableChange>, target: Uuid) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        let change = inserts
            .recv_timeout(remaining)
            .map_err(|e| format!("the target chunk insert was not observed: {e:?}"))?;
        if change_id(&change) == Some(target) {
            return Ok(());
        }
    }
}

/// The `id` column of an observed change, when the change carries its values.
pub(crate) fn change_id(change: &TableChange) -> Option<Uuid> {
    match change.values.as_ref()?.get("id")? {
        TypedValue::Uuid(id) => Some(*id),
        TypedValue::Text(text) => Uuid::parse_str(text).ok(),
        _ => None,
    }
}

/// The keyword score of `source_id` in the BM25 ranking, or `None` when it is not ranked.
pub(crate) fn keyword_score(corpus: &Corpus, source_id: &str) -> Option<f32> {
    corpus.bm25_top_k_by_source(WORD, 10).expect("keyword recall").into_iter().find(|(source, _)| source == source_id).map(|(_, score)| score)
}

/// The number of recalled chunks of `source_id`: one per held vector row that is ranked.
pub(crate) fn recalled_chunk_count(corpus: &Corpus, source_id: &str) -> usize {
    corpus
        .recall(WORD, 10, T_REINGEST)
        .expect("recall the query word")
        .iter()
        .filter(|hit| hit.chunk.source_id == source_id)
        .count()
}

/// The S249 import gate, shared by the three paths. Ingest the identical text, expunge the
/// source, re-add the text through `import`, then re-import it in the same incarnation. The
/// re-add writes one live canonical row with the frontier-named identity and the old row stays
/// scrubbed; the duplicate adds no canonical row, keyword posting or vector row. The counts are
/// read from the canonical rows and the rankings, never from the number of submitted chunks.
pub(crate) fn assert_import_re_add_takes_frontier_identity_and_counts_inserts(
    estate: &SharedCorpus,
    import: impl Fn(&Arc<Corpus>, i64),
) {
    estate.corpus.ingest(TEXT_X, SOURCE_S, T_INGEST).expect("ingest X");
    let original: Vec<Uuid> = chunk_rows_on(&estate.storage, SOURCE_S).iter().map(row_id).collect();
    estate.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("expunge S");
    let frontier = CorpusErasureStore::new(Arc::clone(&estate.storage))
        .erasure_stamp(SOURCE_S)
        .expect("read the frontier")
        .expect("S is erased");

    import(&estate.corpus, T_REINGEST);
    let live: Vec<Row> = chunk_rows_on(&estate.storage, SOURCE_S).into_iter().filter(|row| !row_text(row).is_empty()).collect();
    assert_eq!(live.len(), 1, "the re-add writes one live canonical row (S-249 item 2)");
    assert_eq!(
        row_id(&live[0]),
        frontier_chunk_id(SOURCE_S, TEXT_X, frontier),
        "the re-add takes the frontier-named identity"
    );
    let old_rows: Vec<Row> =
        chunk_rows_on(&estate.storage, SOURCE_S).into_iter().filter(|row| original.contains(&row_id(row))).collect();
    assert!(!old_rows.is_empty() && old_rows.iter().all(|row| row_text(row).is_empty()), "the old row stays scrubbed");

    let canonical = estate.corpus.count().expect("count the canonical chunks");
    let score = keyword_score(&estate.corpus, SOURCE_S);
    let recalled = recalled_chunk_count(&estate.corpus, SOURCE_S);

    import(&estate.corpus, T_REINGEST + 1_000);
    assert_eq!(estate.corpus.count().expect("count the canonical chunks"), canonical, "a duplicate adds no canonical row");
    assert_eq!(keyword_score(&estate.corpus, SOURCE_S), score, "a duplicate adds no keyword posting");
    assert_eq!(recalled_chunk_count(&estate.corpus, SOURCE_S), recalled, "a duplicate adds no vector row");
}
