// schema.rs — GrantStore's `grants` table and schema declarations and the
// constructor that creates the table.

use std::sync::Arc;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::storage::Storage;

use super::{GrantStore, GrantStoreError};

impl GrantStore {
    /// The `grants` table declaration.
    ///
    /// Date columns use `Timestamp`: SQLite stores TEXT ISO-8601 per the
    /// fleet rule, PostgreSQL a TIMESTAMPTZ; `revoked_at` is nullable for
    /// active grants.
    /// `scope_json` and `lifetime_json` are TEXT (JSON) because they are
    /// sum types; `custody_mode` and `reshare` store their discriminant token.
    ///
    /// The three `decay_*` columns hold the mode-4 (`TimeAging`) custody policy
    /// and are NULL for every other mode. Persisted explicitly (not packed into
    /// the `custody_mode` token) so the policy is queryable.
    pub fn grants_table() -> TableDeclaration {
        TableDeclaration::new(
            "grants",
            vec![
                ColumnDeclaration::text("id"),
                ColumnDeclaration::text("grantee_id"),
                ColumnDeclaration::text("scope_json"),
                ColumnDeclaration::int("content_level"),
                ColumnDeclaration::text("custody_mode"),
                ColumnDeclaration::text("lifetime_json"),
                ColumnDeclaration::text("reshare"),
                ColumnDeclaration::float("inference_budget"),
                ColumnDeclaration::timestamp("issued_at"),
                ColumnDeclaration::timestamp("revoked_at").nullable(),
                ColumnDeclaration::blob("signature"),
                // Mode-4 time-aging decay policy. NULL for modes 1–3.
                ColumnDeclaration::int("decay_half_life").nullable(),
                ColumnDeclaration::timestamp("decay_started_at").nullable(),
                ColumnDeclaration::int("decay_floor").nullable(),
                // Nullable JSON slot reserved for future custody metadata (the
                // federation/encryption track, e.g. mode-3 share-policy
                // descriptors) so it needs no migration. Not written on insert
                // and not read yet.
                ColumnDeclaration::json("ext").nullable(),
            ],
            vec!["id".to_string()],
        )
    }

    /// The declaration that owns the `grants` table. Its version is one above
    /// LocusKit's, the version estates already record for this kit ID.
    pub(crate) fn schema_declaration() -> SchemaDeclaration {
        SchemaDeclaration::new(
            "GeniusLocusKit.grants",
            locus_kit::schema::SCHEMA_VERSION + 1,
            vec![Self::grants_table()],
        )
    }

    /// Construct a grant store, creating the `grants` table when `storage` does
    /// not hold it. For the estate upgrade; an open estate uses `existing`.
    ///
    /// Only the `grants` table is opened here. The LocusKit schema is not
    /// merged in: `DrawerStore` owns the LocusKit tables on its own `Storage`.
    /// Separate `Storage` instances for the draw store and the grant store are
    /// acceptable, since PersistenceKit backends (`InMemoryStorage`,
    /// `SqliteStorage`) isolate tables by name and grants have no cross-table
    /// key constraints.
    ///
    /// Returns `GrantStoreError::StorageFailure` with the error's Display text
    /// on open failure.
    pub fn new(storage: Arc<dyn Storage>) -> Result<Self, GrantStoreError> {
        storage
            .open(&Self::schema_declaration())
            .map_err(|error| GrantStoreError::StorageFailure(error.to_string()))?;
        Ok(GrantStore { storage })
    }
}
