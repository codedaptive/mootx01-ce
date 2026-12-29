use std::path::Path;

use observer_sink::StatsStore;
use persistence_kit::{
    BackendConfiguration, EstateConfiguration, IsolationLevel, SchemaLedgerVersion, SqliteStorage,
    Storage, StorageError,
};
use persistence_kit_schema_migrations::{
    migrate_schema, upgrade_storage_layout, SchemaMigrationError, SchemaUpgradeAdmission,
    SchemaUpgradeNotAdmitted,
};

use crate::apply_monitoring_step::apply_monitoring_step;
use crate::stats_store_ladder::stats_store_ladder;
use crate::{StatsStoreUpgrade, StatsStoreUpgradeError};

pub fn upgrade_stats_store(
    path: &str,
    admission: Option<&SchemaUpgradeAdmission>,
) -> Result<StatsStoreUpgrade, StatsStoreUpgradeError> {
    let admission = admission.copied().ok_or(SchemaUpgradeNotAdmitted)?;
    if !Path::new(path).try_exists().map_err(|error| StorageError::BackendError {
        underlying: error.to_string(),
    })? {
        return Ok(StatsStoreUpgrade { from_version: 0, to_version: 0 });
    }
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Default::default(),
        BackendConfiguration::Sqlite {
            path: path.to_string(),
            busy_timeout_secs: 5.0,
        },
    ))?;
    let result = upgrade_layout(&storage, &admission).and_then(|()| upgrade_existing(&storage, &admission));
    let close = storage.close();
    let report = result?;
    close?;
    Ok(report)
}

fn upgrade_layout(
    storage: &SqliteStorage,
    admission: &SchemaUpgradeAdmission,
) -> Result<(), StatsStoreUpgradeError> {
    upgrade_storage_layout(storage, Some(admission))
        .map(|_| ())
        .map_err(|error| match error {
            SchemaMigrationError::NotAdmitted(error) => error.into(),
            SchemaMigrationError::Storage(error) => error.into(),
        })
}

fn upgrade_existing(
    storage: &dyn Storage,
    admission: &SchemaUpgradeAdmission,
) -> Result<StatsStoreUpgrade, StatsStoreUpgradeError> {
    let from_version = match storage.schema_ledger_version_for("ObserverSink")? {
        SchemaLedgerVersion::Absent => 0,
        SchemaLedgerVersion::Version(version) => version,
    };
    if !(1..StatsStore::SCHEMA_VERSION).contains(&from_version) {
        return Ok(StatsStoreUpgrade { from_version, to_version: from_version });
    }
    let mut refused = None;
    let result = storage.transaction(IsolationLevel::Serializable, &mut |tx| {
        apply_monitoring_step(tx)?;
        migrate_schema(storage, &stats_store_ladder(), Some(admission)).map_err(|error| match error {
            SchemaMigrationError::Storage(error) => error,
            SchemaMigrationError::NotAdmitted(error) => {
                refused = Some(error);
                StorageError::BackendError { underlying: error.to_string() }
            }
        })
    });
    if let Some(error) = refused {
        return Err(error.into());
    }
    result?;
    Ok(StatsStoreUpgrade { from_version, to_version: StatsStore::SCHEMA_VERSION })
}
