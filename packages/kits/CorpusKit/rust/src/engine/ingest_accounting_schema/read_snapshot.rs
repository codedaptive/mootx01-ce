use super::{
    decode_checkpoint, malformed, CorpusAccountingResourceToken, CorpusAccountingSnapshot,
    CHECKPOINTS, MODEL_WORK, WORK,
};
use crate::error::{CorpusKitError, CorpusKitResult};
use crate::store_unavailable::store_unavailable;
use persistence_kit::RowStore;
use std::sync::Arc;

/// Inventory current tokens, including retired highwaters, inside the caller's transaction.
/// Historical snapshot blobs are validated but never substituted for current row values.
pub(crate) fn read_snapshot(rows: &Arc<dyn RowStore>) -> CorpusKitResult<CorpusAccountingSnapshot> {
    let checkpoints = rows.query(CHECKPOINTS, None, &[], None, None).map_err(|e| store_unavailable("accounting checkpoints read", e))?;
    let mut estate = None;
    let mut resources = Vec::new();
    let mut unbootstrapped_model = false;
    for row in &checkpoints {
        let checkpoint = decode_checkpoint(row)?;
        if checkpoint.scope_kind == "estate" {
            if estate.replace(checkpoint).is_some() {
                return Err(malformed("duplicate estate checkpoint"));
            }
            continue;
        }
        if checkpoint.accounting_epoch == 0 {
            unbootstrapped_model = true;
        }
        resources.push(CorpusAccountingResourceToken {
            model_id: checkpoint.resource_id,
            accounting_epoch: checkpoint.accounting_epoch,
            revision: checkpoint.revision,
            model_versions: checkpoint.model_versions,
        });
    }
    let Some(estate) = estate else {
        if !resources.is_empty()
            || rows.count(WORK, None).map_err(|e| store_unavailable("accounting work count", e))? != 0
            || rows.count(MODEL_WORK, None).map_err(|e| store_unavailable("accounting model work count", e))? != 0
        {
            return Err(malformed("orphaned ingest-accounting metadata without an estate checkpoint"));
        }
        return Err(CorpusKitError::IngestAccountingMaintenanceRequired);
    };
    if estate.accounting_epoch == 0 || unbootstrapped_model {
        return Err(CorpusKitError::IngestAccountingMaintenanceRequired);
    }
    resources.sort_by(|a, b| a.model_id.cmp(&b.model_id));
    if resources.windows(2).any(|pair| pair[0].model_id == pair[1].model_id) {
        return Err(malformed("duplicate model checkpoint"));
    }
    Ok(CorpusAccountingSnapshot {
        estate_epoch: estate.accounting_epoch,
        estate_revision: estate.revision,
        resources,
    })
}
