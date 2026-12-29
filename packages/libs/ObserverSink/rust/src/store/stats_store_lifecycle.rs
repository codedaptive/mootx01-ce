use persistence_kit::{SchemaLedgerVersion, Storage};

use super::{StatsStore, StatsStoreSchema};
use crate::ObserverSinkError;

impl StatsStore {
    /// Open a new or current store and seed missing controls without upgrading it.
    pub fn open(&self) -> Result<(), ObserverSinkError> {
        let _admission = self.gate.admit_open().ok_or_else(Self::not_open_refusal)?;
        let schema = Self::schema();
        if let SchemaLedgerVersion::Version(stored) = self.storage.schema_ledger_version_for(&schema.kit_id)? {
            if (1..schema.version).contains(&stored) {
                return Err(ObserverSinkError::MigrationRequired {
                    stored,
                    required: schema.version,
                });
            }
        }
        self.storage.open(&schema)?;
        if self.seed_control_if_absent(StatsStoreSchema::MONITORING_KEY, "1")? {
            self.seed_control_if_absent(StatsStoreSchema::MONITORING_SOURCE_KEY, "default")?;
        }
        self.seed_control_if_absent(
            StatsStoreSchema::RETENTION_CUTOFF_KEY,
            "1970-01-01T00:00:00.000Z",
        )?;
        self.gate.mark_opened();
        Ok(())
    }

    /// Close the store permanently after admitted calls finish.
    pub fn close(&self) -> Result<(), persistence_kit::StorageError> {
        self.gate.close();
        self.storage.close()
    }
}
