// The preference-seed capsule's entry point on the coordinator.

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::estate_preference::EstatePreferenceValue;
use genius_locus_kit::handle::EstateHandle;
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::{SchemaMigrationError, SchemaUpgradeAdmission};
use std::sync::Arc;

use super::{preference_seed_keys, recall_ratings_schema_declaration, PreferenceSeedMigrationError};

pub trait PreferenceSeedMigrationExt {
    fn run_preference_seed_migration(
        &self,
        handle: &EstateHandle,
        admission: Option<&SchemaUpgradeAdmission>,
        now_millis: i64,
    ) -> Result<(), PreferenceSeedMigrationError>;
}

impl PreferenceSeedMigrationExt for EstateCoordinator {
    fn run_preference_seed_migration(
        &self,
        handle: &EstateHandle,
        admission: Option<&SchemaUpgradeAdmission>,
        now_millis: i64,
    ) -> Result<(), PreferenceSeedMigrationError> {
        require_schema_upgrade_admission(admission)?;
        let storage = self.migration_storage(handle).ok_or_else(|| {
            PreferenceSeedMigrationError::StorageUnavailable {
                reason: "no storage registered for estate".to_string(),
            }
        })?;

        // Step 1: seed each key as "on" in the preferences table only when
        // neither the table nor the estate manifest holds it. An estate that
        // already carries a value — including "off" — keeps it. A value an
        // older build left in the manifest counts as held: the upgrade's
        // manifest fold carries it into the table after this step and keeps a
        // value the table already holds, so a seed written first would
        // override the user's stored choice. The reads must propagate errors:
        // collapsing a storage failure into None would silently write "on"
        // over an estate that holds "off".
        let estate = self.estate_for(handle).map_err(|e| {
            PreferenceSeedMigrationError::StorageUnavailable {
                reason: format!("estate not open: {e}"),
            }
        })?;
        let table = self.preference_table(handle).map_err(|e| PreferenceSeedMigrationError::StorageUnavailable {
            reason: format!("preferences table unavailable: {e}"),
        })?;
        for key in preference_seed_keys() {
            let read_failed = |e: String| PreferenceSeedMigrationError::StorageUnavailable {
                reason: format!("{} key read failed: {e}", key.as_str()),
            };
            // A table row counts as held whether or not its value reads.
            let held = table.holds_row(key.as_str()).map_err(|e| read_failed(e.to_string()))?
                || estate.meta(key.as_str()).map_err(|e| read_failed(e.to_string()))?.is_some();
            if !held {
                self.provision_preference(handle, key, EstatePreferenceValue::On, now_millis)
                    .map_err(|e| PreferenceSeedMigrationError::SettingWriteFailed {
                        reason: format!("{}: {e}", key.as_str()),
                    })?;
            }
        }

        persistence_kit_schema_migrations::migrate_schema(
            &*storage,
            &recall_ratings_schema_declaration(),
            admission,
        )
        .map_err(|error| match error {
            SchemaMigrationError::NotAdmitted(error) => PreferenceSeedMigrationError::NotAdmitted(error),
            SchemaMigrationError::Storage(error) => PreferenceSeedMigrationError::TableCreateFailed {
                reason: error.to_string(),
            },
        })?;

        // Step 3: advance the estate format to V1_9.
        EstateFormatStore::new(Arc::clone(&storage))
            .stamp(EstateFormatVersion::V1_9, now_millis)
            .map_err(|e| PreferenceSeedMigrationError::StampFailed {
                reason: e.to_string(),
            })
    }
}
