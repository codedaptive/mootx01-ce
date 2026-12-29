// FederationStateActor+FedSyncSchemaDeclaration.swift
//
// The Federation side-table declaration and its migration ladder.
// Over 150 lines: fedSyncSchemaDeclaration is one property of about 150
// lines, and splitting its body is a logic change, not a file split.

import PersistenceKit

extension FederationStateActor {
    /// The Federation side-table declaration, schema v8.
    ///
    /// - v1: `_fed_sync_meta` row-grain HLC
    /// - v2: `_fed_sync_meta_cols` per-column HLC for fieldLevelLWW
    /// - v3: `_fed_pending_skew` schema-skew hold queue
    /// - v4: `_fed_identity` persistent estate identity (I-8)
    /// - v5: `_fed_outbox` durable outbound queue
    /// - v6: `_fed_peers` paired-peer registry
    /// - v7: full-width HLC on every carrier: `sync_hlc_wire`, `col_hlc_wire`
    ///       and the outbox `hlc_wire`. The packed `*_hlc` columns mask
    ///       physicalTime to 40 bits, so a stale write could win against a
    ///       lossless HLC (ColumnHLCStore.swift header). v7 has no backfill step.
    /// - v8: `_fed_outbound_fence` permanent outbound fences
    package static var fedSyncSchemaDeclaration: SchemaDeclaration {
        // Rows from before v7 read NULL here until their next write, which
        // readFedSyncHLC treats as not yet observed.
        let syncHLCWireDecl = ColumnDeclaration(name: "sync_hlc_wire", type: .blob, nullable: true)
        let fedSyncMetaDecl = TableDeclaration(
            name: fedSyncMetaTable,
            columns: [
                ColumnDeclaration(name: "table_name",    type: .text, nullable: false),
                ColumnDeclaration(name: "primary_key",   type: .text, nullable: false),
                // Packed 40-bit HLC: dead, kept because migrations are additive.
                ColumnDeclaration(name: "sync_hlc",      type: .int,  nullable: false,
                                  defaultValue: .int(0)),
                ColumnDeclaration(name: "schema_version",type: .int,  nullable: false,
                                  defaultValue: .int(0)),
                ColumnDeclaration(name: "kit_id",        type: .text, nullable: false,
                                  defaultValue: .text("")),
                // 1 marks a tombstone HLC that outlives its row; GC compacts
                // these after SyncTombstone.gcRetentionSeconds.
                ColumnDeclaration(name: "is_deleted",    type: .int,  nullable: false,
                                  defaultValue: .int(0)),
                syncHLCWireDecl,
            ],
            primaryKey: ["table_name", "primary_key"]
        )

        // _fed_sync_meta_cols mirrors _ck_sync_meta_cols. `col_hlc` is the
        // dead packed column; `col_hlc_wire` (v7) holds the 16-byte
        // HLC.wireBytes that ColumnHLCStore reads.
        let colHLCWireDecl = ColumnDeclaration(name: "col_hlc_wire", type: .blob, nullable: true)
        let fedSyncMetaColsDecl = TableDeclaration(
            name: fedSyncMetaColsTable,
            columns: [
                ColumnDeclaration(name: "table_name",  type: .text, nullable: false),
                ColumnDeclaration(name: "primary_key", type: .text, nullable: false),
                ColumnDeclaration(name: "column_name", type: .text, nullable: false),
                ColumnDeclaration(name: "col_hlc",     type: .int,  nullable: false,
                                  defaultValue: .int(0)),
                colHLCWireDecl,
            ],
            primaryKey: ["table_name", "primary_key", "column_name"]
        )

        // _fed_pending_skew: future-schema records held until an upgrade.
        // schema_version is the sender's; received_at (ISO 8601 TEXT) orders
        // oldest-first eviction; payload is the JSON SyncRecord.
        let fedPendingSkewDecl = TableDeclaration(
            name: fedPendingSkewTable,
            columns: [
                ColumnDeclaration(name: "id",             type: .uuid, nullable: false),
                ColumnDeclaration(name: "table_name",     type: .text, nullable: false),
                ColumnDeclaration(name: "row_key",        type: .text, nullable: false),
                ColumnDeclaration(name: "schema_version", type: .int,  nullable: false,
                                  defaultValue: .int(0)),
                ColumnDeclaration(name: "received_at",    type: .text, nullable: false),
                ColumnDeclaration(name: "payload",        type: .blob, nullable: false),
            ],
            primaryKey: ["id"]
        )

        // _fed_identity: one row, key_id "local", raw 32-byte Ed25519 keys.
        // At rest, SQLCipher covers the estate file.
        let fedIdentityDecl = TableDeclaration(
            name: fedIdentityTable,
            columns: [
                ColumnDeclaration(name: "key_id",     type: .text, nullable: false),
                ColumnDeclaration(name: "secret_key", type: .blob, nullable: false),
                ColumnDeclaration(name: "public_key", type: .blob, nullable: false),
                ColumnDeclaration(name: "created_at", type: .text, nullable: false),
            ],
            primaryKey: ["key_id"]
        )

        // _fed_outbox: JSON SyncRecord payloads awaiting delivery. packed_hlc
        // is the dead 40-bit column, kept because migrations are additive;
        // hlc_wire (v7) orders the newest-wins coalescing in FedOutboxStore.
        let hlcWireDecl = ColumnDeclaration(name: "hlc_wire", type: .blob, nullable: true)
        let fedOutboxDecl = TableDeclaration(
            name: fedOutboxTable,
            columns: [
                ColumnDeclaration(name: "id",          type: .uuid, nullable: false),
                ColumnDeclaration(name: "table_name",  type: .text, nullable: false),
                ColumnDeclaration(name: "row_key",     type: .text, nullable: false),
                ColumnDeclaration(name: "packed_hlc",  type: .int,  nullable: false,
                                  defaultValue: .int(0)),
                ColumnDeclaration(name: "payload",     type: .blob, nullable: false),
                ColumnDeclaration(name: "enqueued_at", type: .text, nullable: false),
                hlcWireDecl,
            ],
            primaryKey: ["id"]
        )

        // _fed_peers: peer_id is a UUID from the first 16 bytes of the peer's
        // public key and the upsert conflict column, so re-pairing is idempotent.
        let fedPeersDecl = TableDeclaration(
            name: fedPeersTable,
            columns: [
                ColumnDeclaration(name: "peer_id",          type: .text, nullable: false),
                ColumnDeclaration(name: "public_key",        type: .blob, nullable: false),
                ColumnDeclaration(name: "family_seed",       type: .int,  nullable: false),
                ColumnDeclaration(name: "family_dimension",  type: .int,  nullable: false),
                ColumnDeclaration(name: "paired_at",         type: .text, nullable: false),
            ],
            primaryKey: ["peer_id"]
        )

        let outboundFenceDecl = TableDeclaration(
            name: FederationSyncEngine.outboundFenceTable,
            columns: [
                ColumnDeclaration(name: "table_name", type: .text, nullable: false),
                ColumnDeclaration(name: "row_key", type: .text, nullable: false),
            ],
            primaryKey: ["table_name", "row_key"]
        )

        let schema = SchemaDeclaration(
            kitID: "ConvergenceKitFederation",
            version: 8,
            tables: [fedSyncMetaDecl, fedSyncMetaColsDecl, fedPendingSkewDecl, fedIdentityDecl, fedOutboxDecl, fedPeersDecl, outboundFenceDecl],
            migrations: [
                // Ladder steps run only for an upgrading estate; a fresh one
                // gets `tables` at v8.
                Migration(fromVersion: 1, toVersion: 2, operations: [
                    .createTable(fedSyncMetaColsDecl),
                ]),
                Migration(fromVersion: 2, toVersion: 3, operations: [
                    .createTable(fedPendingSkewDecl),
                ]),
                Migration(fromVersion: 3, toVersion: 4, operations: [
                    .createTable(fedIdentityDecl),
                ]),
                Migration(fromVersion: 4, toVersion: 5, operations: [
                    .createTable(fedOutboxDecl),
                ]),
                Migration(fromVersion: 5, toVersion: 6, operations: [
                    .createTable(fedPeersDecl),
                ]),
                // v6 → v7: the new wire columns read NULL on existing rows,
                // which every reader treats as not yet observed, so the next
                // edit for that row or column wins and fills the full-width value.
                Migration(fromVersion: 6, toVersion: 7, operations: [
                    .addColumn(table: fedSyncMetaTable, column: syncHLCWireDecl),
                    .addColumn(table: fedSyncMetaColsTable, column: colHLCWireDecl),
                    .addColumn(table: fedOutboxTable, column: hlcWireDecl),
                ]),
                // Prospective fences start empty; no historical rows are repaired.
                Migration(fromVersion: 7, toVersion: 8, operations: [
                    .createTable(outboundFenceDecl),
                ]),
            ]
        )
        return schema
    }
}
