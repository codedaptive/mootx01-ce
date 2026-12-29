//! Over 150 lines: `fed_sync_schema_declaration` is one declaration; splitting it would add functions.

use super::*;

/// The Federation side-table declaration, schema v8, with its ladder.
///
/// Schema version history:
///   v1 — `_fed_sync_meta`      row-grain HLC for the LWW gate and tombstone block
///   v2 — `_fed_sync_meta_cols` per-column HLC for fieldLevelLWW (B-8)
///   v3 — `_fed_pending_skew`   schema-skew hold queue
///   v4 — `_fed_identity`       persistent estate Ed25519 identity (I-8)
///   v5 — `_fed_outbox`         durable outbound SyncRecord queue
///   v6 — `_fed_peers`          persistent paired-peer registry
///   v7 — full-width HLC persistence for every Federation carrier.
///        `_fed_sync_meta` gains `sync_hlc_wire`; `_fed_sync_meta_cols` gains
///        `col_hlc_wire`; `_fed_outbox` gains `hlc_wire`. All three use
///        `HLC.wire_bytes()`, the lossless wire encoding, so no carrier
///        truncates the HLC.
///   v8 — `_fed_outbound_fence` permanent outbound erasure fences, initially empty.
pub fn fed_sync_schema_declaration() -> persistence_kit::SchemaDeclaration {
    use persistence_kit::{ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration};
    // sync_hlc_wire: full-width HLC.wire_bytes(). A NULL/absent value on an
    // existing row is treated as "not yet observed under full-width
    // tracking" everywhere it's read (self-healing).
    let sync_hlc_wire_decl = ColumnDeclaration::blob("sync_hlc_wire").nullable();
    let meta_table = TableDeclaration::new(
        FED_SYNC_META_TABLE,
        vec![
            ColumnDeclaration::text("table_name"),
            ColumnDeclaration::text("primary_key"),
            // LEGACY and dead (40-bit-truncated packed HLC).
            // Retained for additive-migration safety; sync_hlc_wire is
            // authoritative.
            ColumnDeclaration::int("sync_hlc").with_default(TypedValue::Int(0)),
            ColumnDeclaration::int("schema_version").with_default(TypedValue::Int(0)),
            ColumnDeclaration::text("kit_id").with_default(TypedValue::Text(String::new())),
            // is_deleted: 1 for tombstone entries (delete HLC that outlives the row).
            ColumnDeclaration::int("is_deleted").with_default(TypedValue::Int(0)),
            sync_hlc_wire_decl.clone(),
        ],
        vec!["table_name".to_string(), "primary_key".to_string()],
    );
    // col_hlc_wire: full-width (unpacked) column HLC storage via
    // HLC.wire_bytes(). No bit-packing, so no truncation is possible.
    let col_hlc_wire_decl = ColumnDeclaration::blob("col_hlc_wire").nullable();
    let cols_table = TableDeclaration::new(
        FED_SYNC_META_COLS_TABLE,
        vec![
            ColumnDeclaration::text("table_name"),
            ColumnDeclaration::text("primary_key"),
            ColumnDeclaration::text("column_name"),
            // col_hlc: LEGACY and dead (40-bit-truncated packed HLC).
            // Retained only because migrations are additive-only (never drop a
            // column) — see FED_SYNC_META_COLS_TABLE's doc comment.
            ColumnDeclaration::int("col_hlc").with_default(TypedValue::Int(0)),
            col_hlc_wire_decl.clone(),
        ],
        vec![
            "table_name".to_string(),
            "primary_key".to_string(),
            "column_name".to_string(),
        ],
    );
    // _fed_pending_skew: schema-skew hold queue.
    // Holds future-schema records until enable() replays them after schema update.
    let skew_table = TableDeclaration::new(
        FED_PENDING_SKEW_TABLE,
        vec![
            // id: UUID primary key assigned at enqueue time.
            ColumnDeclaration::uuid("id"),
            // table_name: application table the record belongs to.
            ColumnDeclaration::text("table_name"),
            // row_key: UUID as TEXT (primary key of the application row).
            ColumnDeclaration::text("row_key"),
            // schema_version: the wire record's schema_version (sender's version).
            // INT (not Bool) per schema invariants.
            ColumnDeclaration::int("schema_version").with_default(TypedValue::Int(0)),
            // received_at: ISO8601 wall-clock TEXT for oldest-eviction ordering.
            // Date storage is TEXT (ISO8601) per schema invariants.
            ColumnDeclaration::text("received_at"),
            // payload: JSON-encoded SyncRecord (full wire format).
            ColumnDeclaration::blob("payload"),
        ],
        vec!["id".to_string()],
    );
    // Persistent Ed25519 estate identity (I-8).
    // One row per estate (key_id = "local"). At-rest posture: SQLCipher
    // covers the estate file. No custom crypto is added here.
    let identity_table = TableDeclaration::new(
        FED_IDENTITY_TABLE,
        vec![
            ColumnDeclaration::text("key_id"),
            // secret_key: 32-byte Ed25519 private key (SigningKey seed).
            ColumnDeclaration::blob("secret_key"),
            // public_key: 32-byte Ed25519 verifying key.
            ColumnDeclaration::blob("public_key"),
            // created_at: ISO8601 TEXT per schema invariants (never REAL).
            ColumnDeclaration::text("created_at"),
        ],
        vec!["key_id".to_string()],
    );
    // Durable outbound SyncRecord queue.
    // packed_hlc: LEGACY and dead. Retained for additive-migration
    //   safety; hlc_wire is authoritative for the newest-wins coalescing
    //   comparison (fed_outbox_append).
    // hlc_wire: HLC.wire_bytes(), full-width lossless BLOB.
    // enqueued_at: ISO8601 TEXT per schema invariants (never REAL).
    let hlc_wire_decl = ColumnDeclaration::blob("hlc_wire").nullable();
    let outbox_table = TableDeclaration::new(
        FED_OUTBOX_TABLE,
        vec![
            ColumnDeclaration::uuid("id"),
            ColumnDeclaration::text("table_name"),
            ColumnDeclaration::text("row_key"),
            ColumnDeclaration::int("packed_hlc").with_default(TypedValue::Int(0)),
            ColumnDeclaration::blob("payload"),
            ColumnDeclaration::text("enqueued_at"),
            hlc_wire_decl.clone(),
        ],
        vec!["id".to_string()],
    );
    // Persistent paired-peer registry (_fed_peers).
    // One row per peer that has completed the signed Ed25519 pairing
    // handshake. Reloaded by enable() so pairing survives estate reopen.
    let peers_table = TableDeclaration::new(
        FED_PEERS_TABLE,
        vec![
            // peer_id: deterministic UUID from first 16 bytes of public key.
            ColumnDeclaration::text("peer_id"),
            // public_key: raw 32-byte Ed25519 verifying key.
            ColumnDeclaration::blob("public_key"),
            // family_seed: HyperplaneFamilySpec.seed (u64 → INT64 bit-cast).
            ColumnDeclaration::int("family_seed"),
            // family_dimension: HyperplaneFamilySpec.dimension (u32 → INT64).
            ColumnDeclaration::int("family_dimension"),
            // paired_at: ISO8601 wall-clock TEXT (never REAL per schema invariants).
            ColumnDeclaration::text("paired_at"),
        ],
        vec!["peer_id".to_string()],
    );
    // Each backend owns its declaration; Federation never reads CloudKit's fence.
    let fence_table = TableDeclaration::new(
        FED_OUTBOUND_FENCE_TABLE,
        vec![
            ColumnDeclaration::text("table_name"),
            ColumnDeclaration::text("row_key"),
        ],
        vec!["table_name".to_string(), "row_key".to_string()],
    );
    let schema = SchemaDeclaration::new(
        "ConvergenceKitFederation",
        8,
        vec![
            meta_table,
            cols_table.clone(),
            skew_table.clone(),
            identity_table.clone(),
            outbox_table.clone(),
            peers_table.clone(),
            fence_table.clone(),
        ],
    )
    .with_migrations(vec![
        // v1 → v2: add _fed_sync_meta_cols per-column HLC side table
        // for fieldLevelLWW column-grain apply (B-8).
        Migration {
            from_version: 1,
            to_version: 2,
            operations: vec![SchemaOperation::CreateTable(cols_table)],
        },
        // v2 → v3: add _fed_pending_skew schema-skew hold queue.
        // Holds future-schema records until enable() replays them after the
        // local manifest schema version is updated.
        Migration {
            from_version: 2,
            to_version: 3,
            operations: vec![SchemaOperation::CreateTable(skew_table)],
        },
        // v3 → v4: add _fed_identity persistent estate identity (I-8).
        Migration {
            from_version: 3,
            to_version: 4,
            operations: vec![SchemaOperation::CreateTable(identity_table)],
        },
        // v4 → v5: add _fed_outbox durable outbound queue. Entries survive
        // process restart (drain-on-enable, retain-on-failure).
        Migration {
            from_version: 4,
            to_version: 5,
            operations: vec![SchemaOperation::CreateTable(outbox_table)],
        },
        // v5 → v6: add _fed_peers persistent paired-peer registry.
        // This migration runs for estates upgrading from v5.
        // Fresh installs bypass migrations and use the current tables array.
        Migration {
            from_version: 5,
            to_version: 6,
            operations: vec![SchemaOperation::CreateTable(peers_table)],
        },
        // v6 → v7: full-width HLC persistence for every Federation carrier.
        // Adds sync_hlc_wire to _fed_sync_meta, col_hlc_wire to _fed_sync_meta_cols,
        // and hlc_wire to _fed_outbox. AddColumn leaves existing rows' new column
        // NULL; a NULL/absent wire value is treated as "not yet observed under
        // full-width tracking" everywhere it's read (self-healing — see
        // read_fed_sync_hlc/read_fed_tombstone_hlc and read_fed_column_hlcs), so
        // the next incoming edit for that row/column always wins and repopulates
        // the full-width value.
        Migration {
            from_version: 6,
            to_version: 7,
            operations: vec![
                SchemaOperation::AddColumn { table: FED_SYNC_META_TABLE.to_string(), column: sync_hlc_wire_decl },
                SchemaOperation::AddColumn { table: FED_SYNC_META_COLS_TABLE.to_string(), column: col_hlc_wire_decl },
                SchemaOperation::AddColumn { table: FED_OUTBOX_TABLE.to_string(), column: hlc_wire_decl },
            ],
        },
        // The fence starts empty; existing outbox and HLC rows are untouched.
        Migration {
            from_version: 7,
            to_version: 8,
            operations: vec![SchemaOperation::CreateTable(fence_table)],
        },
    ]);
    schema
}
