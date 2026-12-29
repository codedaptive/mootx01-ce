// Seeding and log reads shared by the vocabulary-observation cases (DP1, WB1, TX1, TX2).
use super::*;

// ─── Vocabulary observation: setup and reads ─────────────────────────────────

/// Every logged call that names the v3 vocabulary table, in call order.
pub(crate) fn vocab_accesses(log: &AccessLog) -> Vec<TableAccess> {
    log.lock()
        .expect("access log lock")
        .iter()
        .filter(|access| access.table == VOCAB_TABLE)
        .cloned()
        .collect()
}

/// Whether the log holds `operation` against `table`.
pub(crate) fn logged(log: &AccessLog, operation: &str, table: &str) -> bool {
    log.lock()
        .expect("access log lock")
        .iter()
        .any(|access| access.operation == operation && access.table == table)
}

/// Seed a non-sentinel counts row through the real storage (setup).
pub(crate) fn seed_counts_row(
    st: &Arc<dyn Storage>,
    model_id: &str,
    counts: &[u8],
    doc_count: i64,
    vocab_size: i64,
) {
    let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
    values.insert("model_id".into(), TypedValue::Text(model_id.into()));
    values.insert("model_version".into(), TypedValue::Text(MODEL_VERSION.into()));
    values.insert("counts".into(), TypedValue::Blob(counts.to_vec()));
    values.insert("doc_count".into(), TypedValue::Int(doc_count));
    values.insert("vocab_size".into(), TypedValue::Int(vocab_size));
    values.insert("updated_at".into(), TypedValue::Timestamp(PERSIST_MILLIS));
    st.row_store()
        .upsert(
            "corpus_provider_counts",
            values,
            &["model_id".into(), "model_version".into()],
        )
        .expect("upsert stale counts row");
}

/// Seed the state a non-retrain write must replace, through the real storage:
/// a non-sentinel counts row with the stale anchors, one legacy v3 vocab row
/// (via the explicit v3 API), and one v4 payload for `model_id` (via the v4
/// API). Each seeded piece is read back and checked before the case proceeds.
pub(crate) fn seed_stale_state(st: &Arc<dyn Storage>, store: &CorpusProviderCountsStore, model_id: &str) {
    seed_counts_row(
        st,
        model_id,
        STALE_COUNTS,
        STALE_DOC_COUNT as i64,
        STALE_VOCAB_SIZE as i64,
    );
    store
        .replace_vocab_into(
            model_id,
            MODEL_VERSION,
            &[(LEGACY_TERM.to_string(), vector(5))],
            &st.row_store(),
        )
        .expect("seed legacy v3 vocab row");
    store
        .replace_term_payloads_into(
            model_id,
            &[(STALE_TERM.to_string(), vector(6))],
            &st.row_store(),
        )
        .expect("seed stale v4 payload");

    let seeded = store
        .load(model_id, MODEL_VERSION)
        .expect("load seeded counts")
        .expect("seeded counts row must be present");
    assert!(
        !is_invalidated_counts(&seeded.counts),
        "precondition: the seeded row must not be the sentinel, or the write would take the sentinel early return"
    );
    assert_eq!(seeded.counts, STALE_COUNTS, "precondition: seeded counts blob");
    assert_eq!(seeded.document_count, STALE_DOC_COUNT, "precondition: seeded doc anchor");
    assert_eq!(seeded.vocab_size, STALE_VOCAB_SIZE, "precondition: seeded vocab anchor");
    assert_eq!(
        store
            .load_vocab(model_id, MODEL_VERSION)
            .expect("load seeded v3 rows"),
        vec![(LEGACY_TERM.to_string(), vector(5))],
        "precondition: seeded v3 vocab row"
    );
    assert_eq!(
        store
            .load_term_payloads(model_id)
            .expect("load seeded v4 payloads"),
        vec![(STALE_TERM.to_string(), vector(6))],
        "precondition: seeded v4 payload"
    );
}

/// Swift's whole-blob target shares one dictionary term with the foreign model.
pub(crate) fn seed_shared_payloads(st: &Arc<dyn Storage>, store: &CorpusProviderCountsStore) {
    store.replace_term_payloads_into(RI_MODEL, &[
        (STALE_TERM.to_string(), vector(6)),
        ("shared-term".to_string(), vector(7)),
    ], &st.row_store()).expect("seed target shared payloads");
    store.replace_term_payloads_into("lsa-v1", &foreign_payloads(), &st.row_store())
        .expect("seed foreign payloads");
}

/// Sorted to compare with reads independently of row order.
pub(crate) fn foreign_payloads() -> Vec<(String, Vec<u8>)> {
    vec![("lsa-only".to_string(), vector(9)), ("shared-term".to_string(), vector(8))]
}

pub(crate) fn assert_foreign_payloads(store: &CorpusProviderCountsStore) {
    let mut payloads = store.load_term_payloads("lsa-v1").expect("read foreign payloads");
    payloads.sort();
    assert_eq!(payloads, foreign_payloads(), "another model's payloads must survive");
}

/// Exercise the public entry through a recording wrapper over the real supplied
/// transaction. Propagate persist failures; rollback only after a successful persist.
pub(crate) fn persist_transaction(
    st: &Arc<dyn Storage>, store: &CorpusProviderCountsStore,
    provider: &dyn TrainableEmbeddingBasis, commit: bool, log: &AccessLog,
) {
    let mut persisted: Option<CorpusKitResult<()>> = None;
    let outcome = st.transaction(IsolationLevel::Serializable, &mut |tx: &dyn StorageTransaction| {
        let row_store = recording(tx.row_store(), log);
        let result = store.persist_counts_into(
            provider, RI_MODEL, MODEL_VERSION,
            if commit { 3 } else { 99 },
            if commit { 7 } else { 123 },
            if commit { PERSIST_MILLIS } else { ROLLBACK_MILLIS },
            &row_store, false,
        );
        let succeeded = result.is_ok();
        persisted = Some(result);
        if commit && succeeded {
            Ok(())
        } else {
            Err(StorageError::BackendError { underlying: "injected abort after persist".to_string() })
        }
    });
    persisted.expect("transaction block must run").expect("persist must succeed before transaction outcome");
    assert_eq!(outcome.is_ok(), commit, "transaction must have the requested outcome");
}
