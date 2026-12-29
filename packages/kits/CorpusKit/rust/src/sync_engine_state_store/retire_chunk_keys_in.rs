use super::CorpusSyncEngineKind;
use persistence_kit::StorageResult;

/// Retire only covered chunk keys, through the owning engine's public transaction APIs.
/// Each UUID can contribute two spellings and the table equality binds one more value.
/// Batches of 449 therefore stay below 900 total bindings for drops as well as fences.
pub(crate) fn retire_chunk_keys_in(
    txn: &dyn persistence_kit::StorageTransaction, engines: &[CorpusSyncEngineKind], keys: &[uuid::Uuid],
) -> StorageResult<()> {
    for engine in engines {
        match engine {
            CorpusSyncEngineKind::Federation => {
                for keys in keys.chunks(449) {
                    convergence_kit::fed_outbox_delete_entries(txn, "chunks", keys)?;
                    convergence_kit::fed_outbound_fence_entries(txn, "chunks", keys)?;
                    convergence_kit::fed_pending_skew_delete_entries(txn, "chunks", keys)?;
                }
            }
        }
    }
    Ok(())
}
