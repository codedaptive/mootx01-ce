use super::{malformed, read_checkpoint, KIT_ID};
use crate::error::CorpusKitResult;
use crate::store_unavailable::store_unavailable;
use persistence_kit::{SchemaLedgerVersion, Storage};
use std::sync::Arc;

/// Inspect the ledger and structural estate marker without registration, repair or a transaction.
/// A ready row is durable metadata, not evidence of a resident installation.
pub(crate) fn bootstrap_needed(storage: &Arc<dyn Storage>) -> CorpusKitResult<bool> {
    match storage.schema_ledger_version_for(KIT_ID).map_err(|e| store_unavailable("accounting schema version read", e))? {
        SchemaLedgerVersion::Absent | SchemaLedgerVersion::Version(0) => Ok(true),
        SchemaLedgerVersion::Version(1) => Ok(read_checkpoint("estate", "", &storage.row_store())?
            .is_none_or(|checkpoint| checkpoint.maintenance_state != "ready")),
        SchemaLedgerVersion::Version(version) => Err(malformed(format!(
            "unsupported ingest-accounting schema version {version}"
        ))),
    }
}
