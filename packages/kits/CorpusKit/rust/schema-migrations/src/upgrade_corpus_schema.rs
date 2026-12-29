use crate::former_kit_ids::former_kit_ids;
use crate::migrate_admitted::migrate_admitted;
use crate::migrate_basis_meta::migrate_basis_meta;
use crate::migrate_corpus_bundle::migrate_corpus_bundle;
use crate::migrate_provider_counts::migrate_provider_counts;
use crate::prepare_ledger::prepare_ledger;
use crate::recorded_declarations::recorded_declarations;
use crate::refuse_postgres_corpus_upgrade::refuse_postgres_corpus_upgrade;
use crate::upgrade_profiles::upgrade_profiles;
use crate::CorpusSchemaUpgradeError;
use corpus_kit::schema_upgrade_seam::{former_ids, ledger_version};
use corpus_kit::{CorpusKitError, EmbeddingModelConfig};
use persistence_kit::Storage;
use persistence_kit_schema_migrations::{SchemaUpgradeAdmission, SchemaUpgradeNotAdmitted};
use queuekit::{QueueBackend, QueueKit};
use std::sync::Arc;
use synapsekit::{VectorRepresentationClaims, VectorStore};

/// Bring every corpus kit the store records to its declared version. A store with a profile row
/// first gets one ledger row per component of that profile (`upgrade_profiles`); then each kit
/// below its declared version takes its own hops. A store at the current layout is unchanged.
/// PostgreSQL stores that need work are refused before any write.
pub fn upgrade_corpus_schema<B: QueueBackend>(
    storage: Arc<dyn Storage>,
    admission: Option<&SchemaUpgradeAdmission>,
    queue: &QueueKit<B>,
    models: &[EmbeddingModelConfig],
    now_millis: i64,
) -> Result<(), CorpusSchemaUpgradeError> {
    let admission = admission.ok_or(SchemaUpgradeNotAdmitted)?;
    if models.is_empty() {
        return Err(CorpusKitError::InvalidConfiguration(
            "Corpus migrate requires at least one embedding model".into(),
        ).into());
    }
    let declarations = recorded_declarations(storage.as_ref())?;
    let former: Vec<_> = [VectorStore::KIT_ID, VectorRepresentationClaims::KIT_ID]
        .into_iter()
        .flat_map(|id| former_ids(former_kit_ids(id), id))
        .collect();
    refuse_postgres_corpus_upgrade(storage.as_ref(), &declarations, &former)?;
    upgrade_profiles(&storage, admission)?;
    for declaration in &declarations {
        let id = declaration.kit_id.as_str();
        let mut version = ledger_version(storage.as_ref(), id)?;
        if version == 0 {
            prepare_ledger(storage.as_ref(), id)?;
            version = ledger_version(storage.as_ref(), id)?;
        }
        if version <= 0 || version >= declaration.version {
            continue;
        }
        match id {
            "CorpusKit" => migrate_corpus_bundle(storage.as_ref(), declaration, version, admission, now_millis)?,
            "CorpusKitCounts" => {
                migrate_provider_counts(storage.as_ref(), declaration, admission, queue, now_millis)?
            }
            "CorpusKitBasis" => {
                migrate_basis_meta(storage.as_ref(), declaration, admission, &format!("corpus migrate {id}"))?
            }
            _ => migrate_admitted(storage.as_ref(), declaration, admission, &format!("corpus migrate {id}"))?,
        }
    }
    Ok(())
}
