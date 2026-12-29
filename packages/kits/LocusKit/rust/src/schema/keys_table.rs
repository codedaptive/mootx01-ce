use super::*;

// ---------------------------------------------------------------------------
// keys (encryption-key registry)
// ---------------------------------------------------------------------------

/// At-rest encryption key registry (federation disclosure controls Appendix A.1).
/// Maps a stable key identifier to the wrapped key bytes. `wrapped` holds the data
/// key wrapped by the platform keystore (Secure Enclave / TPM); the registry
/// must never hold a raw unwrapped key.
///
/// `created_at` is TEXT ISO8601 per the fleet date-storage rule — stored via
/// `ColumnType::Timestamp` (PersistenceKit emits TEXT ISO8601 for that type).
///
/// `drawers.keyID` references `key_id`. A drawer record under an absent key is
/// unreadable, not missing (Appendix A.1).
///
/// Nothing writes this table: it is declared and stays empty. The per-row
/// content key is not kept here. In row-encryption mode an open store holds it
/// in its encryption configuration, `EstateEncryptionConfig.key` in both ports
/// (the row-encryption constructor, Swift `EstateEncryptionConfig(.rowEncryption)`
/// and Rust `EstateEncryptionConfig::row_encryption()`, mints a fresh one), and
/// PersistenceKit's row seal (`encryptedForWrite` / `encrypted_for_write`)
/// reads it from there. `wrapped`
/// must hold a key wrapped by the platform keystore (Secure Enclave / TPM),
/// never a raw key: writing a raw key here would be a security regression.
///
/// Column layout. Must stay identical to the other port's declaration:
///   key_id    TEXT NOT NULL PRIMARY KEY   — stable opaque identifier
///   algorithm TEXT NOT NULL               — e.g. "AES-GCM-256"
///   wrapped   BLOB NOT NULL               — key bytes from platform keystore
///   created_at TIMESTAMP (TEXT ISO8601)   — creation instant
///   ext       JSON (nullable)             — forward-compat slot
pub fn keys_table() -> TableDeclaration {
    TableDeclaration {
        name: "keys".to_string(),
        columns: vec![
            ColumnDeclaration::text("key_id"),
            ColumnDeclaration::text("algorithm"),
            ColumnDeclaration::blob("wrapped"),
            ColumnDeclaration::timestamp("created_at"),
            // Reserve-space forward-compat slot. Nullable `.json`,
            // present from schema v2. Reserves the slot, not a shape: future
            // key-registry metadata (rotation lineage, KMS provider tags)
            // serializes here migration-free. 1.0 writes NULL and never reads it.
            ColumnDeclaration::json("ext").nullable(),
        ],
        primary_key: vec!["key_id".to_string()],
        unique_constraints: Vec::new(),
        generated_columns: Vec::new(),
        append_only: false,
        hashable: false,
    }
}
