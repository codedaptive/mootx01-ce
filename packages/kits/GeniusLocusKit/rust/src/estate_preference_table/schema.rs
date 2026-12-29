// EstatePreferenceTable: its declaration, constructors, protection mode, and the table's existence.

use std::sync::Arc;

use persistence_kit::{ColumnDeclaration as C, SchemaDeclaration, Storage, StorageError, TableDeclaration};

use super::EstatePreferenceTable;

impl EstatePreferenceTable {
    /// The table name.
    pub const TABLE_NAME: &'static str = "estate_preferences";
    /// The kit ID recorded in PersistenceKit's migrations table.
    pub const KIT_ID: &'static str = "GeniusLocusKitPreferences";

    /// The declaration. `keyID` is nullable: only a row sealed on a Mode 2
    /// estate carries one.
    pub fn schema_declaration() -> SchemaDeclaration {
        SchemaDeclaration::new(Self::KIT_ID, 1, vec![TableDeclaration::new(
            Self::TABLE_NAME,
            vec![C::text("key"), C::text("value"), C::text("keyID").nullable(), C::text("updated_at")],
            vec!["key".into()],
        )])
    }

    /// The table over `storage`; its audit events name the storage
    /// configuration's estate.
    pub fn new(storage: Arc<dyn Storage>) -> Self {
        let estate_id = storage.configuration().estate_id;
        Self { storage, estate_id }
    }

    /// The table over `storage` whose audit events name `estate_id`; the
    /// coordinator's `preference_table` passes the handle's.
    pub fn with_estate(storage: Arc<dyn Storage>, estate_id: uuid::Uuid) -> Self {
        Self { storage, estate_id }
    }

    /// The estate the table's audit events name.
    pub fn estate_id(&self) -> uuid::Uuid {
        self.estate_id
    }

    /// Whether the storage configuration leaves this table's values unencrypted:
    /// PostgreSQL without row encryption, or any other backend with plaintext or
    /// encryption off. For in-memory storage this still reports the configured mode.
    pub fn stores_in_clear(&self) -> bool {
        let configuration = self.storage.configuration();
        if matches!(configuration.backend, persistence_kit::BackendConfiguration::Postgresql { .. }) {
            return configuration.encryption_config.mode != persistence_kit::EncryptionMode::RowEncryption;
        }
        matches!(
            configuration.encryption_config.mode,
            persistence_kit::EncryptionMode::Plaintext | persistence_kit::EncryptionMode::Off
        )
    }

    /// Create the table when it is absent; a no-op when it exists.
    pub fn ensure(&self) -> Result<(), StorageError> {
        self.storage.open(&Self::schema_declaration())
    }

    /// Whether the table exists in this estate. The ledger decides: version 0
    /// is absent. A recorded table has its declaration registered on this
    /// storage with `open_existing` (no DDL, no write) before this returns, so
    /// the read or delete that follows is declared on this instance, a reopened
    /// one included (S-205 item 5). Every reader and `remove` call this first;
    /// writers go through `ensure`, which opens the declaration itself. Errs
    /// when the recorded table does not validate against the declaration, or
    /// the ledger records a version this build does not declare.
    pub fn exists(&self) -> Result<bool, StorageError> {
        if self.storage.current_schema_version_for(Self::KIT_ID)? <= 0 {
            return Ok(false);
        }
        self.storage.open_existing(&Self::schema_declaration())?;
        Ok(true)
    }
}
