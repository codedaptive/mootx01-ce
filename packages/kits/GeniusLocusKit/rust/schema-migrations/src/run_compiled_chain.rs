// The capsule dispatch behind the migration chain, in each build's two forms.
// Held whole past 150 lines: the dispatch is one function whose feature-gated
// steps share one storage handle and one report.

// The capsules' functions and extension traits are crate-root names, present
// as the feature gates below select them.
use crate::*;
use genius_locus_kit::estate_format::EstateFormatVersion;
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;
#[cfg(all(
    feature = "migration-v1-18-to-v1-19",
    any(
        feature = "migration-v1-9-to-v1-10",
        feature = "migration-v1-10-to-v1-11",
        feature = "migration-v1-11-to-v1-12",
        feature = "migration-v1-12-to-v1-13",
        feature = "migration-v1-13-to-v1-14",
        feature = "migration-v1-14-to-v1-15",
        feature = "migration-v1-15-to-v1-16",
        feature = "migration-v1-16-to-v1-17",
        feature = "migration-v1-17-to-v1-18",
    )
))]
use std::sync::Arc;

/// The capsule dispatch behind `run_migration_chain`, entered only for a
/// historical stamp between the compiled floor and the current format.
#[cfg(feature = "migration-v1-18-to-v1-19")]
pub(super) fn run_compiled_chain(
    coordinator: &mut genius_locus_kit::coordinator::EstateCoordinator,
    handle: &genius_locus_kit::handle::EstateHandle,
    admission: Option<&SchemaUpgradeAdmission>,
    now_millis: i64,
    models: Vec<corpus_kit::EmbeddingModelConfig>,
    found: EstateFormatVersion,
) -> Result<MigrationChainReport, MigrationChainError> {
    #[cfg(feature = "migration-v1-4-to-v1-5")]
    {
        coordinator.rewrite_storage_ledger_kit_ids(handle, admission).map_err(|error| {
            MigrationChainError::Capsule(format!("storage-ledger-kit-id rewrite: {error}"))
        })?;
    }
    #[cfg(feature = "migration-v1-0-to-v1-1")]
    if found < EstateFormatVersion::V1_1 {
        coordinator.run_shared_content_migration(handle, admission, now_millis, models)
            .map_err(|error| {
                MigrationChainError::Capsule(format!("shared-content migration: {error}"))
            })?;
    }
    #[cfg(not(feature = "migration-v1-0-to-v1-1"))]
    let _ = models;
    #[cfg(not(any(
        feature = "migration-v1-0-to-v1-1",
        feature = "migration-v1-4-to-v1-5",
        feature = "migration-v1-5-to-v1-6",
        feature = "migration-v1-6-to-v1-7",
        feature = "migration-v1-7-to-v1-8",
        feature = "migration-v1-8-to-v1-9",
        feature = "migration-v1-9-to-v1-10",
        feature = "migration-v1-10-to-v1-11",
        feature = "migration-v1-11-to-v1-12",
        feature = "migration-v1-12-to-v1-13",
        feature = "migration-v1-13-to-v1-14",
        feature = "migration-v1-14-to-v1-15",
        feature = "migration-v1-15-to-v1-16",
        feature = "migration-v1-16-to-v1-17",
        feature = "migration-v1-17-to-v1-18",
    )))]
    let _ = found;
    #[cfg(feature = "migration-v1-4-to-v1-5")]
    if found < EstateFormatVersion::V1_5 {
        coordinator.run_storage_ledger_kit_id_migration(handle, admission, now_millis)
            .map_err(|error| {
                MigrationChainError::Capsule(format!(
                    "storage-ledger-kit-id migration: {error}"
                ))
            })?;
    }
    #[cfg(feature = "migration-v1-5-to-v1-6")]
    if found < EstateFormatVersion::V1_6 {
        coordinator.run_index_composition_column_drop_migration(handle, admission, now_millis)
            .map_err(|error| {
                MigrationChainError::Capsule(format!(
                    "index-composition column-drop migration: {error}"
                ))
            })?;
    }
    #[cfg(feature = "migration-v1-6-to-v1-7")]
    if found < EstateFormatVersion::V1_7 {
        coordinator.run_whole_record_float_vacuum_migration(handle, admission, now_millis)
            .map_err(|error| {
                MigrationChainError::Capsule(format!(
                    "whole-record float vacuum migration: {error}"
                ))
            })?;
    }
    #[cfg(feature = "migration-v1-7-to-v1-8")]
    if found < EstateFormatVersion::V1_8 {
        coordinator.run_fact_extraction_setting_migration(handle, admission, now_millis)
            .map_err(|error| {
                MigrationChainError::Capsule(format!(
                    "fact-extraction-setting migration: {error}"
                ))
            })?;
    }
    #[cfg(feature = "migration-v1-8-to-v1-9")]
    if found < EstateFormatVersion::V1_9 { coordinator.run_preference_seed_migration(handle, admission, now_millis)
        .map_err(|error| {
            MigrationChainError::Capsule(format!(
                "preference-seed migration: {error}"
            ))
        })?;
    }
    let storage = coordinator.migration_storage(handle).ok_or_else(|| MigrationChainError::Storage("no storage registered".into()))?;
    #[cfg(feature = "migration-v1-9-to-v1-10")]
    if found < EstateFormatVersion::V1_10 {
        migrate_matrix_records(Arc::clone(&storage), admission, &uuid_string(handle), now_millis, Default::default())
            .map_err(|e| MigrationChainError::Capsule(e.to_string()))?;
    }
    #[cfg(feature = "migration-v1-10-to-v1-11")]
    if found < EstateFormatVersion::V1_11 {
        migrate_fact_derivations(Arc::clone(&storage), admission, now_millis)
            .map_err(|e| MigrationChainError::Capsule(format!("fact derivation schema: {e}")))?;
    }
    #[cfg(feature = "migration-v1-11-to-v1-12")]
    if found < EstateFormatVersion::V1_12 {
        migrate_wing_lexicon(Arc::clone(&storage), admission, now_millis)
            .map_err(|e| MigrationChainError::Capsule(format!("wing lexicon schema: {e}")))?;
    }
    #[cfg(feature = "migration-v1-12-to-v1-13")]
    if found < EstateFormatVersion::V1_13 {
        migrate_fact_canonical_values(Arc::clone(&storage), admission, now_millis)
            .map_err(|e| MigrationChainError::Capsule(format!("canonical fact values: {e}")))?;
    }
    #[cfg(feature = "migration-v1-13-to-v1-14")]
    if found < EstateFormatVersion::V1_14 {
        migrate_derivation_coordination(Arc::clone(&storage), admission, now_millis)
            .map_err(|e| MigrationChainError::Capsule(format!("derivation coordination: {e}")))?;
    }
    #[cfg(feature = "migration-v1-14-to-v1-15")]
    if found < EstateFormatVersion::V1_15 {
        migrate_template_mask(Arc::clone(&storage), admission, now_millis)
            .map_err(|e| MigrationChainError::Capsule(format!("template mask: {e}")))?;
    }
    #[cfg(feature = "migration-v1-15-to-v1-16")]
    if found < EstateFormatVersion::V1_16 {
        migrate_derivation_quality_rank(Arc::clone(&storage), admission, now_millis)
            .map_err(|e| MigrationChainError::Capsule(format!("derivation quality rank: {e}")))?;
    }
    #[cfg(feature = "migration-v1-16-to-v1-17")]
    let report = if found < EstateFormatVersion::V1_17 {
        MigrationChainReport {
            grant_unreadable_ids: migrate_grant_wire_form(Arc::clone(&storage), admission, now_millis)
                .map_err(|e| MigrationChainError::Capsule(format!("grant wire form: {e}")))?
                .unreadable_ids,
        }
    } else {
        MigrationChainReport::default()
    };
    #[cfg(not(feature = "migration-v1-16-to-v1-17"))]
    let report = MigrationChainReport::default();
    #[cfg(feature = "migration-v1-17-to-v1-18")]
    if found < EstateFormatVersion::V1_18 {
        migrate_tombstone_shared_rows(Arc::clone(&storage), admission, now_millis)
            .map_err(|e| MigrationChainError::Capsule(format!("tombstone shared rows: {e}")))?;
    }
    migrate_posture_declaration_stamp(storage, admission, now_millis)
        .map_err(|e| MigrationChainError::Capsule(format!("posture declaration stamp: {e}")))?;
    Ok(report)
}

#[cfg(feature = "migration-v1-9-to-v1-10")]
fn uuid_string(handle: &genius_locus_kit::handle::EstateHandle) -> String {
    let b = handle.estate_uuid;
    format!("{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        b[0],b[1],b[2],b[3],b[4],b[5],b[6],b[7],b[8],b[9],b[10],b[11],b[12],b[13],b[14],b[15])
}

/// No compiled chain reaches the current format, so a historical estate
/// cannot be served by this build. The estate is refused with
/// `NoHistoricalMigrationsCompiled`.
#[cfg(not(feature = "migration-v1-18-to-v1-19"))]
pub(super) fn run_compiled_chain(
    _coordinator: &mut genius_locus_kit::coordinator::EstateCoordinator,
    _handle: &genius_locus_kit::handle::EstateHandle,
    _admission: Option<&SchemaUpgradeAdmission>,
    _now_millis: i64,
    _models: Vec<corpus_kit::EmbeddingModelConfig>,
    found: EstateFormatVersion,
) -> Result<MigrationChainReport, MigrationChainError> {
    Err(MigrationChainError::NoHistoricalMigrationsCompiled {
        found,
        current: EstateFormatVersion::CURRENT,
    })
}
