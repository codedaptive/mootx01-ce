use crate::migrate_admitted::migrate_admitted;
use crate::CorpusSchemaUpgradeError;
use corpus_kit::reindex_latch::{reindex_required, REINDEX_STREAM_ID};
use corpus_kit::schema_upgrade_seam::{invalidate_all_counts_into, reindex_is_owed, store_unavailable};
use corpus_kit::CorpusKitError;
use persistence_kit::{with_transaction, IsolationLevel, SchemaDeclaration, Storage};
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;
use queuekit::{QueueBackend, QueueKit, StreamId};

const STEP: &str = "corpus migrate CorpusKitCounts";

pub(crate) fn migrate_provider_counts<B: QueueBackend>(
    storage: &dyn Storage,
    declaration: &SchemaDeclaration,
    admission: &SchemaUpgradeAdmission,
    queue: &QueueKit<B>,
    now_millis: i64,
) -> Result<(), CorpusSchemaUpgradeError> {
    reindex_required(queue, storage, now_millis)
        .map_err(|e| CorpusKitError::StoreUnavailable(format!("{STEP}: reindex latch: {e}")))?;
    let owed = if storage.table_exists("manifest").map_err(|e| store_unavailable(STEP, e))? {
        reindex_is_owed(storage).map_err(|e| store_unavailable(STEP, e))?
    } else {
        !queue.live_jobs(&StreamId(REINDEX_STREAM_ID.into()))
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("{STEP}: live jobs: {e:?}")))?
            .is_empty()
    };
    if !owed {
        return Err(CorpusKitError::StoreUnavailable(
            "corpus migrate counts: the counts rebuild could not be queued".into(),
        ).into());
    }
    with_transaction(
        storage,
        IsolationLevel::Serializable,
        |txn| {
            migrate_admitted(storage, declaration, admission, STEP)?;
            Ok(invalidate_all_counts_into(&txn.row_store())?)
        },
        |e| store_unavailable(STEP, e).into(),
    )
}
