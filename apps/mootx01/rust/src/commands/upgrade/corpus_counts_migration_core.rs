use persistence_kit_schema_migrations::SchemaUpgradeAdmission;

use super::estate_queue::estate_queue;
use super::*;

/// Corpus-counts migration: clear the legacy text-keyed vocab rows and zero the
/// stale counts blobs so the next reindex starts from a clean slate.
///
/// ## What this step does
///
///   1. DELETE all rows from `corpus_provider_vocab` — the text-keyed v3 table
///      superseded by the v4 integer-keyed pair (`corpus_provider_term_dictionary`
///      + `corpus_provider_term_payload`). These are large blobs accumulated by
///      the distributional providers and are no longer read; keeping them wastes
///      disk and adds to every SQLite VACUUM's work.
///
///   2. UPDATE all rows in `corpus_provider_counts` SET counts = empty blob —
///      zeros the opaque provider-serialized counts blob, which has been
///      invalidated by the schema change. `doc_count` and `vocab_size` are
///      durable monotone anchors and are intentionally preserved.
///
///   3. Call `reindex_required` at the tail to enqueue a reindex marker job
///      and set the estate-manifest latch. If the enqueue does not take (queue
///      not reachable), the deferral line is printed and the next upgrade retries.
///
/// ## Failure posture
///
/// The DELETE and UPDATE are both full-table passes executed synchronously.
/// If either fails (e.g. `corpus_provider_vocab` is absent: CorpusKit creates it
/// with its counts store's declaration and v2 -> v3 migration), the step returns
/// the owner error. Earlier successful
/// writes are not rolled back by this CLI boundary.
/// `mootx01 upgrade` is the only migration vehicle — the next run retries.
///
/// The estate-mutation core of the corpus-counts migration, extracted so a
/// test can drive the REAL operations on a scratch estate without the
/// daemon-quiesce wrapper (which acts on the machine-global daemon and must
/// never run from a test). `run_corpus_counts_migration` is quiesce + this
/// + restart + report; everything that touches estate bytes is HERE.
pub(crate) fn corpus_counts_migration_core(
    estate_config: &persistence_kit::storage::EstateConfiguration,
    admission: &SchemaUpgradeAdmission,
    now_ms: i64,
) -> Result<(usize, usize), StepCause> {
    use corpus_kit::reindex_latch::reindex_required;
    use persistence_kit::sqlite::SqliteStorage;
    use persistence_kit::storage::Storage;
    use persistence_kit::predicate::StoragePredicate;
    use persistence_kit::types::TypedValue;
    use std::collections::BTreeMap;
    use std::sync::Arc;

    let storage: Arc<dyn Storage> =
        Arc::new(SqliteStorage::new(estate_config.clone()).map_err(StepCause::owner_display)?);

    let vocab_deleted = storage
        .row_store()
        .delete("corpus_provider_vocab", &StoragePredicate::IsTrue)
        .map_err(|e| StepCause::owner_debug(e).context("vocab table delete failed"))?;

    let mut zero_counts: BTreeMap<String, TypedValue> = BTreeMap::new();
    zero_counts.insert(
        "counts".to_string(),
        TypedValue::Blob(
            corpus_kit::corpus_provider_counts_store::INVALIDATED_COUNTS_SENTINEL.to_vec(),
        ),
    );
    let counts_updated = storage
        .row_store()
        .update("corpus_provider_counts", zero_counts, &StoragePredicate::IsTrue)
        .map_err(|e| StepCause::owner_debug(e).context("counts blob zero failed"))?;

    {
        let readback = storage
            .row_store()
            .query("corpus_provider_counts", None, &[], None, None)
            .map_err(|e| StepCause::owner_debug(e).context("counts read-back query failed"))?;
        for row in &readback {
            let model_id = row
                .get("model_id")
                .map(|v| format!("{v:?}"))
                .unwrap_or_else(|| "?".into());
            let model_version = row
                .get("model_version")
                .map(|v| format!("{v:?}"))
                .unwrap_or_else(|| "?".into());
            match row.get("counts") {
                Some(TypedValue::Blob(b))
                    if corpus_kit::corpus_provider_counts_store::is_invalidated_counts(b) => {}
                Some(TypedValue::Blob(b)) => {
                    return Err(StepCause::refused(format!(
                        "counts read-back: row ({model_id}, {model_version}) counts blob \
                         is not the invalidation sentinel (len={}); migration left \
                         undecodable state on disk",
                        b.len()
                    )));
                }
                other => {
                    return Err(StepCause::refused(format!(
                        "counts read-back: row ({model_id}, {model_version}) counts column \
                         has unexpected shape {other:?}; expected Blob — migration cannot \
                         verify the invalidation sentinel"
                    )));
                }
            }
        }
    }

    let queue = estate_queue(estate_config, admission)?;
    reindex_required(&queue, storage.as_ref(), now_ms)
        .map_err(|e| StepCause::owner_display(e).context("reindex latch"))?;

    storage.close().map_err(StepCause::owner_display)?;
    Ok((vocab_deleted, counts_updated))
}
