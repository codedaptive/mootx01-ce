// Frontier-scrub and fence-rollback fixtures: the restored-counts readers, scrub violation checks
// and fence state readers the transaction_frontier_scrub and fence_rollback tests use.
// Past 150 lines: the fixtures the transaction_frontier_scrub and fence_rollback tests share; one setup file keeps them in one place.
use super::*;

/// The covered text of the transaction gate. Its token is absent from every filler text.
pub(crate) const TEXT_NOVEL: &str = "quokka burrow survey notes.";

pub(crate) const NOVEL_TOKEN: &str = "quokka";

/// A non-stopword of the filler text `TEXT_T_PADDED`: the restored probe must hold it.
pub(crate) const SEED_TERM: &str = "gardening";

/// Observations from a fresh random-indexing probe restored under its own persisted model key.
pub(crate) struct RestoredCounts {
    restored: bool,
    vocab: usize,
    seed_present: bool,
    novel_present: bool,
}

/// Restore the persisted counts of the estate into a fresh real random-indexing provider, through
/// the public counts store, and read its vocabulary size and the novel token's presence.
pub(crate) fn restored_counts(storage: &Arc<dyn Storage>) -> Result<RestoredCounts, String> {
    let mut probe = RandomIndexingProvider::new();
    let model_id = probe.model_id().to_string();
    let model_version = probe.model_version().to_string();
    let restored = CorpusProviderCountsStore::new(Arc::clone(storage))
        .restore_counts_into(&mut probe, &model_id, &model_version)
        .map_err(|e| format!("the counts restore failed: {e:?}"))?;
    Ok(RestoredCounts {
        restored,
        vocab: probe.counts_vocabulary_size(),
        seed_present: probe.counts_contains_term(SEED_TERM),
        novel_present: probe.counts_contains_term(NOVEL_TOKEN),
    })
}

/// The violations of a restored probe at one phase, against the live baseline: the persisted
/// counts restore, their vocabulary equals the live anchor, and the novel token is absent.
pub(crate) fn restored_violations(route: &str, phase: &str, restored: &RestoredCounts, baseline: usize) -> Vec<String> {
    let mut violations = Vec::new();
    if !restored.restored {
        violations.push(format!("{route} ({phase}): the persisted counts did not restore into the probe"));
    }
    if restored.vocab != baseline {
        violations.push(format!(
            "{route} ({phase}): the restored vocabulary is {}, the live anchor is {baseline}",
            restored.vocab
        ));
    }
    if !restored.seed_present {
        violations.push(format!("{route} ({phase}): the restored counts lack the seed term {SEED_TERM}"));
    }
    if restored.novel_present {
        violations.push(format!("{route} ({phase}): the restored counts hold the novel token {NOVEL_TOKEN}"));
    }
    violations
}

/// The number of rows of `table` whose `column` holds `value` in the estate.
pub(crate) fn index_rows(storage: &Arc<dyn Storage>, table: &str, column: &str, value: &str) -> usize {
    let predicate = StoragePredicate::Eq(Column::new(table, column), TypedValue::Text(value.to_string()));
    storage.row_store().count(table, Some(&predicate)).expect("count the index rows")
}

/// One filler ingest of another source seeds the live clock and the counts. The anchor it leaves
/// is the baseline that the covered admission must not move.
pub(crate) fn seed_filler_and_baseline(device: &ArmedDevice) -> Result<usize, String> {
    device.corpus.ingest(TEXT_T_PADDED, SOURCE_T, T_INGEST).map_err(|e| format!("the filler ingest failed: {e:?}"))?;
    device.corpus.maintained_vocab_anchor().map_err(|e| format!("the anchor read failed: {e:?}"))
}

/// The violations of one route that writes TEXT_NOVEL into SOURCE_S after the decorator is armed.
/// The frontier is recorded once after chunk allocation and before the canonical transaction opens.
/// That transaction must keep the allocated identity and stamp, scrub text and hash, and exclude
/// the covered chunk from keyword postings, document lengths and the live vocabulary anchor.
pub(crate) fn scrub_violations(
    route: &str,
    device: &ArmedDevice,
    frontier: HLC,
    baseline: usize,
    write: impl FnOnce(&Corpus) -> Result<(), String>,
) -> Result<Vec<String>, String> {
    let mut violations = Vec::new();
    if baseline == 0 {
        violations.push(format!("{route}: precondition: the filler left no counted vocabulary"));
    }
    device.decorator.arm();
    write(&device.corpus)?;
    let fired = device.decorator.fired();
    if fired != 1 {
        violations.push(format!("{route}: the frontier was recorded {fired} times, expected once"));
    }
    let rows = chunk_rows_on(&device.storage, SOURCE_S);
    match rows.as_slice() {
        [row] => violations.extend(allocated_row_violations(route, row, frontier)),
        _ => violations.push(format!("{route}: expected one canonical row for S, found {}", rows.len())),
    }
    let anchor = device.corpus.maintained_vocab_anchor().map_err(|e| format!("{route}: the anchor read failed: {e:?}"))?;
    if anchor != baseline {
        violations.push(format!("{route}: the live vocabulary anchor moved from {baseline} to {anchor}"));
    }
    let id = plain_chunk_id(SOURCE_S, TEXT_NOVEL).to_string();
    let doclens = index_rows(&device.storage, "iix_doclens", "item_id", &id);
    let postings = index_rows(&device.storage, "iix_termfreqs", "item_id", &id);
    let novel = index_rows(&device.storage, "iix_termfreqs", "term", NOVEL_TOKEN);
    if doclens > 0 {
        violations.push(format!("{route}: the covered chunk has {doclens} keyword document-length rows"));
    }
    if postings > 0 {
        violations.push(format!("{route}: the covered chunk has {postings} keyword postings"));
    }
    if novel > 0 {
        violations.push(format!("{route}: the novel token has {novel} keyword postings"));
    }
    Ok(violations)
}

/// The checks on the one chunk row a write left for SOURCE_S: its original identity and stamp,
/// no text, and no content hash.
pub(crate) fn allocated_row_violations(route: &str, row: &Row, frontier: HLC) -> Vec<String> {
    let mut violations = Vec::new();
    if row_id(row) != plain_chunk_id(SOURCE_S, TEXT_NOVEL) {
        violations.push(format!("{route}: the allocated chunk does not keep its pre-frontier identity"));
    }
    let stamp = stamp_of(row);
    if stamp.physical_time != T_INGEST || stamp > frontier {
        violations.push(format!("{route}: the allocated stamp {stamp:?} is not the original stamp at or below the frontier"));
    }
    if !row_text(row).is_empty() {
        violations.push(format!("{route}: the allocated chunk keeps its text after the frontier was recorded"));
    }
    if !matches!(row.get("content_hash"), None | Some(TypedValue::Null)) {
        violations.push(format!("{route}: the scrubbed chunk keeps a content hash"));
    }
    violations
}

/// The scrubbed direct route. After the covered admission the vocabulary anchor is unchanged, the
/// raw `vectors` table holds no row under either spelling of the chunk id (any model, any generation,
/// any payload kind), and a reopen with a fresh random-indexing provider restores the same anchor.
/// Fresh probes restored through the public counts store check vocabulary size, the seeded term's
/// presence and the novel token's absence both before arming and after the covered attempt.
pub(crate) fn direct_scrub_violations(frontier: HLC) -> Result<Vec<String>, String> {
    const ROUTE: &str = "direct ingest";
    let device = armed_device("scrub-direct", frontier);
    let baseline = seed_filler_and_baseline(&device)?;
    let before_arm = restored_violations(ROUTE, "before the arm", &restored_counts(&device.storage)?, baseline);
    let mut violations = scrub_violations(ROUTE, &device, frontier, baseline, |corpus| {
        corpus.ingest(TEXT_NOVEL, SOURCE_S, T_INGEST).map_err(|e| format!("{ROUTE}: the write failed: {e:?}"))
    })?;
    violations.extend(before_arm);
    // Read the persisted counts again alongside the live anchor. A fully covered direct attempt
    // returns before the counts flush, so the seeded persisted counts must remain unchanged.
    violations.extend(restored_violations(
        ROUTE,
        "after the covered attempt",
        &restored_counts(&device.storage)?,
        baseline,
    ));
    let id = plain_chunk_id(SOURCE_S, TEXT_NOVEL);
    for spelling in [id.to_string(), id.to_string().to_uppercase()] {
        let predicate = StoragePredicate::Eq(Column::new("vectors", "item_id"), TypedValue::Text(spelling.clone()));
        let rows = device
            .storage
            .row_store()
            .query("vectors", Some(&predicate), &[], None, None)
            .map_err(|e| format!("{ROUTE}: the vector read failed: {e:?}"))?;
        if !rows.is_empty() {
            violations.push(format!("{ROUTE}: a vector row in some generation is held for {spelling}"));
        }
    }
    let restored = restored_anchor(device)?;
    if restored != baseline {
        violations.push(format!("{ROUTE}: the restored anchor is {restored}, the live baseline is {baseline}"));
    }
    Ok(violations)
}

/// The sharded import route. The import embeds nothing by contract, so no vector payload is read
/// on this route and its vector observation is not claimed.
pub(crate) fn sharded_scrub_violations(frontier: HLC) -> Result<Vec<String>, String> {
    const ROUTE: &str = "sharded import";
    let device = armed_device("scrub-sharded", frontier);
    let baseline = seed_filler_and_baseline(&device)?;
    let mut violations = restored_violations(ROUTE, "before the arm", &restored_counts(&device.storage)?, baseline);
    // The import persists no counts: the maintained-counts flush is deferred to the next ingest or
    // reindex. So the restored probe is read before the arm only. The post-admission observation on
    // this route is the live anchor, checked inside `scrub_violations`.
    violations.extend(scrub_violations(ROUTE, &device, frontier, baseline, |corpus| {
        corpus
            .ingest_batch_import(&[(TEXT_NOVEL.to_string(), SOURCE_S.to_string(), T_INGEST)])
            .map_err(|e| format!("{ROUTE}: the import failed: {e:?}"))
    })?);
    Ok(violations)
}

/// Reopen the estate of `device` over a fresh random-indexing provider, restore the persisted
/// counts, and read the vocabulary anchor. In the covered-attempt case these are the seed's counts.
pub(crate) fn restored_anchor(device: ArmedDevice) -> Result<usize, String> {
    let ArmedDevice { corpus, storage, decorator, _scratch: scratch } = device;
    drop((corpus, storage, decorator));
    let storage = open_estate(&scratch);
    let corpus = Corpus::open(Arc::clone(&storage), ri_model()).map_err(|e| format!("the reopen failed: {e:?}"))?;
    corpus.maintained_vocab_anchor().map_err(|e| format!("the restored anchor read failed: {e:?}"))
}

/// Queued `_fed_outbox` rows of `table`, read on the raw storage.
pub(crate) fn outbox_queued_on(storage: &Arc<dyn Storage>, table: &str) -> usize {
    let predicate = StoragePredicate::Eq(Column::new("_fed_outbox", "table_name"), TypedValue::Text(table.to_string()));
    storage.row_store().count("_fed_outbox", Some(&predicate)).expect("count the outbox")
}

/// The canonical and fence state of two sources as one comparable string: their chunk rows, the
/// erasure facts, the source roots, the queued outbox per table, and the fence rows.
pub(crate) fn fence_state_of(storage: &Arc<dyn Storage>, covered: &str, unaffected: &str) -> String {
    let rows = storage.row_store();
    let chunks = |source: &str| -> Vec<Row> {
        let predicate = StoragePredicate::Eq(Column::new("chunks", "source_id"), TypedValue::Text(source.into()));
        rows.query("chunks", Some(&predicate), &[], None, None)
            .expect("read the chunk rows")
            .into_iter()
            .map(|row| row.values)
            .collect()
    };
    let outbox = |table: &str| -> usize {
        let predicate = StoragePredicate::Eq(Column::new("_fed_outbox", "table_name"), TypedValue::Text(table.into()));
        rows.count("_fed_outbox", Some(&predicate)).expect("count the outbox")
    };
    let erasures: Vec<Row> = rows
        .query("corpus_erasures", None, &[], None, None)
        .expect("read the erasure rows")
        .into_iter()
        .map(|row| row.values)
        .collect();
    let roots: Vec<Row> = rows
        .query("corpus_metadata", None, &[], None, None)
        .expect("read the source roots")
        .into_iter()
        .map(|row| row.values)
        .collect();
    let fence = rows.count("_fed_outbound_fence", None).expect("count the fence");
    format!(
        "{:?}|{:?}|{:?}|{:?}|{}|{}|{}",
        chunks(covered),
        chunks(unaffected),
        erasures,
        roots,
        outbox("chunks"),
        outbox("corpus_erasures"),
        fence
    )
}
