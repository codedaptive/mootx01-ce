//! The 1.7 → 1.8 fact-extraction-setting capsule's entry point on the coordinator.

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::estate_preference::{EstatePreferenceKey, EstatePreferenceValue};
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::handle::EstateHandle;
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;
use std::sync::Arc;

use super::FactExtractionSettingMigrationError;

pub trait FactExtractionSettingMigrationExt {
    fn run_fact_extraction_setting_migration(
        &self,
        handle: &EstateHandle,
        admission: Option<&SchemaUpgradeAdmission>,
        now_millis: i64,
    ) -> Result<(), FactExtractionSettingMigrationError>;
}

impl FactExtractionSettingMigrationExt for EstateCoordinator {
    fn run_fact_extraction_setting_migration(
        &self,
        handle: &EstateHandle,
        admission: Option<&SchemaUpgradeAdmission>,
        now_millis: i64,
    ) -> Result<(), FactExtractionSettingMigrationError> {
        require_schema_upgrade_admission(admission)?;
        let storage = self.migration_storage(handle).ok_or_else(|| {
            FactExtractionSettingMigrationError::StorageUnavailable {
                reason: "no storage registered for estate".to_string(),
            }
        })?;

        // Step 1: seed `fact_extraction = "off"` in the preferences table only
        // when neither the table nor the estate manifest holds the key. An
        // estate that already carries a value — including "on" — keeps it. A
        // value an older build left in the manifest counts as held: the
        // upgrade's manifest fold carries it into the table after this step
        // and keeps a value the table already holds, so a seed written first
        // would override the user's stored choice. The reads must propagate
        // errors: collapsing a storage failure into None would silently write
        // "off" over an estate that holds "on".
        let estate = self.estate_for(handle).map_err(|e| {
            FactExtractionSettingMigrationError::StorageUnavailable {
                reason: format!("estate not open: {e}"),
            }
        })?;
        let key = EstatePreferenceKey::FactExtraction.as_str();
        let read_failed = |e: String| FactExtractionSettingMigrationError::StorageUnavailable {
            reason: format!("fact_extraction key read failed: {e}"),
        };
        // A table row counts as held whether or not its value reads.
        let held = self
            .preference_table(handle)
            .map_err(|e| read_failed(e.to_string()))?
            .holds_row(key)
            .map_err(|e| read_failed(e.to_string()))?;
        let held = held || estate.meta(key).map_err(|e| read_failed(e.to_string()))?.is_some();
        if !held {
            self.provision_preference(
                handle,
                EstatePreferenceKey::FactExtraction,
                EstatePreferenceValue::Off,
                now_millis,
            )
            .map_err(|e| FactExtractionSettingMigrationError::SettingWriteFailed {
                reason: e.to_string(),
            })?;
        }

        // Step 2: advance the estate format to V1_8.
        EstateFormatStore::new(Arc::clone(&storage))
            .stamp(EstateFormatVersion::V1_8, now_millis)
            .map_err(|e| FactExtractionSettingMigrationError::StampFailed {
                reason: e.to_string(),
            })
    }
}
