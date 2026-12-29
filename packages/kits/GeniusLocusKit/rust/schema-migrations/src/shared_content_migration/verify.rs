// The migration's verification step: legacy tables gone, coverage complete, protected state unchanged.

use corpus_kit::content::CorpusContentSource;
use corpus_kit::{CorpusContentEngine, CorpusIndexStateStore};
use genius_locus_kit::intake::LocusDrawerContentSource;
use persistence_kit::{Storage, TypedValue};
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;
use std::collections::BTreeSet;
use std::sync::Arc;
use synapsekit::VectorRepresentationClaims;

use super::protected_baseline::{protected_baseline, protected_vectors_fold};
use super::storage_failure::storage_failure;
use crate::synapse_error_description::synapse_error_description;
use super::{SharedContentMigrationError, SharedContentMigrationRecord, SharedContentMigrationState};

pub(super) fn verify(
    record: &SharedContentMigrationRecord,
    storage: &Arc<dyn Storage>,
    admission: Option<&SchemaUpgradeAdmission>,
    source: &LocusDrawerContentSource,
    engine: &CorpusContentEngine,
) -> Result<(), SharedContentMigrationError> {
    let row_store = storage.row_store();
    if row_store.count("chunks", None).is_ok() {
        return Err(SharedContentMigrationError::VerificationFailed {
            reason: "legacy chunks table still present after retirement".to_string(),
        });
    }
    if row_store.count("corpus_metadata", None).is_ok() {
        return Err(SharedContentMigrationError::VerificationFailed {
            reason: "legacy corpus_metadata table still present after retirement".to_string(),
        });
    }
    let active_ids: BTreeSet<String> = source
        .active_content_ids()
        .map_err(|e| storage_failure(SharedContentMigrationState::Verified, e))?
        .into_iter()
        .collect();
    let legacy_chunks: BTreeSet<&String> = record.legacy_chunk_ids.iter().collect();
    let vector_rows = row_store
        .query("vectors", None, &[], None, None)
        .map_err(|e| storage_failure(SharedContentMigrationState::Verified, e))?;
    for row in &vector_rows {
        if let Some(TypedValue::Text(item_id)) = row.get("item_id") {
            if legacy_chunks.contains(&item_id.to_uppercase()) {
                return Err(SharedContentMigrationError::VerificationFailed {
                    reason: format!("chunk-keyed vector survived the selective delete: {item_id}"),
                });
            }
        }
    }
    let index_state = CorpusIndexStateStore::new(Arc::clone(storage));
    let indexed: BTreeSet<String> = index_state
        .all_states()
        .map_err(|e| storage_failure(SharedContentMigrationState::Verified, e))?
        .into_iter()
        .map(|s| s.content_id)
        .filter(|id| !id.starts_with('\u{1F}'))
        .collect();
    if !active_ids.is_subset(&indexed) {
        let missing: Vec<String> = active_ids.difference(&indexed).take(5).cloned().collect();
        return Err(SharedContentMigrationError::VerificationFailed {
            reason: format!(
                "rebuild coverage gap — unindexed drawers: {}",
                missing.join(", ")
            ),
        });
    }
    // Per-provider coverage: every wired provider must cover every active
    // Drawer under its CURRENT basis generation, and every trainable
    // provider must actually be trained (unless the estate is empty —
    // providers train at first ingest). The migration is not complete
    // while any configured lane is dark.
    for (model_id, basis_digest) in engine.provider_generations() {
        if basis_digest.is_empty() && !active_ids.is_empty() {
            return Err(SharedContentMigrationError::VerificationFailed {
                reason: format!("provider {model_id} is untrained after basesTrained"),
            });
        }
        let covered = engine
            .covered_count(&model_id)
            .map_err(|e| storage_failure(SharedContentMigrationState::Verified, e))?
            .unwrap_or(0);
        if covered < active_ids.len() {
            return Err(SharedContentMigrationError::VerificationFailed {
                reason: format!(
                    "provider {model_id} covers {covered}/{} drawers",
                    active_ids.len()
                ),
            });
        }
    }
    let current = protected_baseline(storage, admission, &BTreeSet::new())?;
    for (table, fold) in &record.protected_baseline {
        if table == "vectors:protected" {
            continue;
        }
        if current.get(table) != Some(fold) {
            return Err(SharedContentMigrationError::VerificationFailed {
                reason: format!("protected table {table} changed during migration"),
            });
        }
    }
    if let Some(baseline_fold) = record.protected_baseline.get("vectors:protected") {
        let claims = VectorRepresentationClaims::new(Arc::clone(storage));
        let corpus_models: BTreeSet<String> = claims
            .claims(corpus_kit::CLAIMS_CONSUMER)
            .map_err(|e| storage_failure(SharedContentMigrationState::Verified, synapse_error_description(e)))?
            .into_iter()
            .map(|k| k.model_id)
            .collect();
        let rebuilt: BTreeSet<String> = indexed;
        let mut exclusions: BTreeSet<String> = BTreeSet::new();
        for row in &vector_rows {
            let (
                Some(TypedValue::Text(item_id)),
                Some(TypedValue::Int(vector_index)),
                Some(TypedValue::Text(model_id)),
            ) = (
                row.get("item_id"),
                row.get("vector_index"),
                row.get("model_id"),
            )
            else {
                continue;
            };
            if rebuilt.contains(item_id) && corpus_models.contains(model_id) {
                exclusions.insert(format!("{item_id}|{vector_index}|{model_id}"));
            }
        }
        let refold = protected_vectors_fold(storage, admission, &exclusions)?;
        if &refold != baseline_fold {
            return Err(SharedContentMigrationError::VerificationFailed {
                reason: "shared/unrelated vector bytes changed during migration".to_string(),
            });
        }
    }
    Ok(())
}
