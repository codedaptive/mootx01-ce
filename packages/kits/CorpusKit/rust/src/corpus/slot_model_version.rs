// slot_model_version.rs: `Corpus::slot_model_version`, a slot's model version.

use super::*;

impl Corpus {
    /// A slot's provider modelVersion, read under that slot's handle lock. Used
    /// to key the basis row (model_id, model_version). Stable for the corpus
    /// lifetime; not cached because it is only needed on the basis-store paths.
    pub(super) fn slot_model_version(slot: &ProviderSlot) -> CorpusKitResult<String> {
        let guard = slot
            .handle
            .lock()
            .map_err(|_| CorpusKitError::StoreUnavailable("provider lock poisoned".into()))?;
        Ok(guard.provider().model_version().to_string())
    }
}
