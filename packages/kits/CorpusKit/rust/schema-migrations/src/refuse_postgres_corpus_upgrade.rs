use corpus_kit::schema_upgrade_seam::{below_current_schema, ledger_version, FormerKitId};
use corpus_kit::{CorpusKitError, CorpusKitResult};
use persistence_kit::{BackendConfiguration, SchemaDeclaration, Storage};

pub(crate) fn refuse_postgres_corpus_upgrade(
    storage: &dyn Storage,
    declarations: &[SchemaDeclaration],
    former_kit_ids: &[FormerKitId],
) -> CorpusKitResult<()> {
    if !matches!(storage.configuration().backend, BackendConfiguration::Postgresql { .. }) {
        return Ok(());
    }
    if let Some(below) = below_current_schema(declarations, former_kit_ids, &mut |id| ledger_version(storage, id))? {
        return Err(CorpusKitError::StoreUnavailable(format!(
            "{}: Corpus migrate does not upgrade a PostgreSQL estate",
            below.reason
        )));
    }
    Ok(())
}
