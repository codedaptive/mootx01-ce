use super::{decode_checkpoint, malformed, CorpusAccountingCheckpoint, CHECKPOINTS};
use crate::error::CorpusKitResult;
use crate::store_unavailable::store_unavailable;
use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use std::sync::Arc;

/// Read and strictly decode one checkpoint through the supplied row handle.
pub(crate) fn read_checkpoint(
    scope_kind: &str,
    resource_id: &str,
    rows: &Arc<dyn RowStore>,
) -> CorpusKitResult<Option<CorpusAccountingCheckpoint>> {
    let selected = rows
        .query(
            CHECKPOINTS,
            Some(&StoragePredicate::And(vec![
                StoragePredicate::Eq(
                    Column::new(CHECKPOINTS, "scope_kind"),
                    TypedValue::Text(scope_kind.to_string()),
                ),
                StoragePredicate::Eq(
                    Column::new(CHECKPOINTS, "resource_id"),
                    TypedValue::Text(resource_id.to_string()),
                ),
            ])),
            &[],
            None,
            None,
        )
        .map_err(|e| store_unavailable("accounting checkpoint read", e))?;
    if selected.len() > 1 {
        return Err(malformed("duplicate ingest-accounting checkpoint"));
    }
    let Some(row) = selected.first() else {
        return Ok(None);
    };
    let checkpoint = decode_checkpoint(row)?;
    if checkpoint.scope_kind != scope_kind || checkpoint.resource_id != resource_id {
        return Err(malformed("checkpoint key differs from requested key"));
    }
    Ok(Some(checkpoint))
}
