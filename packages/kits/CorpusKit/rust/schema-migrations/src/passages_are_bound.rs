use corpus_kit::schema_upgrade_seam::{is_token_windows_fingerprint, store_unavailable};
use corpus_kit::{CorpusIndexConfigurationStore, CorpusKitError, CorpusKitResult};
use persistence_kit::Storage;
use std::sync::Arc;

const STEP: &str = "corpus migrate: standalone passages";

/// Whether the standalone store is bound to a token-windows index policy, so its layout holds
/// the passage ranges.
pub(crate) fn passages_are_bound(storage: &Arc<dyn Storage>) -> CorpusKitResult<bool> {
    if !storage.table_exists("corpus_index_configuration").map_err(|e| store_unavailable(STEP, e))? {
        return Ok(false);
    }
    let fingerprint = CorpusIndexConfigurationStore::new(storage.clone())
        .fingerprint()
        .map_err(|e| match e {
            CorpusKitError::StoreUnavailable(m) => CorpusKitError::StoreUnavailable(format!("{STEP}: {m}")),
            other => other,
        })?;
    Ok(fingerprint.is_some_and(|f| is_token_windows_fingerprint(&f)))
}
