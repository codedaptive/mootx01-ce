use corpus_kit::schema_upgrade_seam::store_unavailable;
use corpus_kit::CorpusKitResult;
use persistence_kit::Storage;
use synapsekit::{VectorRepresentationClaims, VectorStore};

pub(crate) fn prepare_ledger(storage: &dyn Storage, kit_id: &str) -> CorpusKitResult<()> {
    match kit_id {
        VectorStore::KIT_ID => VectorStore::prepare_schema_ledger(storage)
            .map_err(|e| store_unavailable("corpus migrate: vector ledger rename", e)),
        VectorRepresentationClaims::KIT_ID => VectorRepresentationClaims::prepare_schema_ledger(storage)
            .map_err(|e| store_unavailable("corpus migrate: claims ledger rename", e)),
        _ => Ok(()),
    }
}
