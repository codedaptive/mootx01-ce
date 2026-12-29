// CKSideSchema+Declaration.swift
//
// The side-table SchemaDeclaration: every _ck_* table, index and migration.
//
// Over 150 lines: it is one stored property whose single initializer builds
// every table declaration that the migrations share; splitting it would
// restructure the initializer, not move code.

import Foundation
import PersistenceKit

extension CKSideSchema {

    // MARK: - Schema declaration (package: callers use ensure; Federation attaches it read-only)

    package static let declaration: SchemaDeclaration = {
        // sync_hlc_wire: full-width HLC.wireBytes. Comparisons use it in place of
        // the legacy `sync_hlc` packed column. The v9 → v10 step only adds the
        // nullable column; nothing fills it for rows written before v10.
        let syncHLCWireDecl = ColumnDeclaration(name: "sync_hlc_wire", type: .blob, nullable: true)
        let syncMetaDecl = TableDeclaration(
            name: syncMetaTable,
            columns: [
                ColumnDeclaration(name: "table_name",     type: .text, nullable: false),
                ColumnDeclaration(name: "primary_key",    type: .text, nullable: false),
                // LEGACY 40-bit packed HLC. Kept for additive-migration safety;
                // sync_hlc_wire is authoritative.
                ColumnDeclaration(name: "sync_hlc",       type: .int,  nullable: false,
                                  defaultValue: .int(0)),
                ColumnDeclaration(name: "schema_version", type: .int,  nullable: false,
                                  defaultValue: .int(0)),
                // is_deleted: 1 when this entry records a delete tombstone HLC that
                // must outlive the row so that stale resurrects are still gated. Used by
                // tombstone GC to identify entries eligible for compaction after
                // SyncTombstone.gcRetentionSeconds. Int, not Bool (schema invariants).
                ColumnDeclaration(name: "is_deleted",     type: .int,  nullable: false,
                                  defaultValue: .int(0)),
                ColumnDeclaration(name: "kit_id",         type: .text, nullable: false,
                                  defaultValue: .text("")),
                syncHLCWireDecl,
            ],
            primaryKey: ["table_name", "primary_key"]
        )

        // _ck_outbox schema (as of v10):
        //   id           — UUID primary key for per-record confirm().
        //   table_name   — application table the change belongs to.
        //   row_key      — UUID as TEXT (primary key of the application row).
        //   event        — change kind: "insert", "update", or "delete".
        //                  Stored as TEXT, not Bool, per schema invariant.
        //   values       — JSON-encoded SyncValueMap for insert/update; absent
        //                  (null) for delete events.
        //   hlc          — LEGACY 40-bit packed HLC (Int64). Not read; coalescing
        //                  uses hlc_wire.
        //   enqueued_at  — ISO8601 wall-clock string for observability.
        //   retry_count  — cumulative count of failed push attempts.
        //                  Int, default 0 (not Bool per schema invariants).
        //   is_parked    — 1 when the entry has permanently failed (quota or size
        //                  exceeded). Int, default 0 (not Bool per schema invariants).
        //   column_hlcs  — JSON-encoded ColumnHLCMap for fieldLevelLWW outbox entries.
        //                  Null for entries written before v6 or for non-fieldLevelLWW
        //                  tables. The push path decodes this and passes it to
        //                  CKRecordMapping to populate moot_sync_column_hlcs in the CKRecord.
        //   hlc_wire     — HLC.wireBytes(hlc), 16-byte BLOB. The coalescing and
        //                  ordering key. The table was added after v1.0.33 and holds
        //                  no shipped rows, so it needs no backfill.
        let retryCountDecl  = ColumnDeclaration(name: "retry_count",  type: .int,  nullable: false,
                                                defaultValue: .int(0))
        let isParkDecl      = ColumnDeclaration(name: "is_parked",    type: .int,  nullable: false,
                                                defaultValue: .int(0))
        let columnHLCsDecl  = ColumnDeclaration(name: "column_hlcs",  type: .blob, nullable: true)
        let hlcWireDecl     = ColumnDeclaration(name: "hlc_wire",     type: .blob, nullable: true)

        let outboxDecl = TableDeclaration(
            name: outboxTable,
            columns: [
                ColumnDeclaration(name: "id",          type: .uuid, nullable: false),
                ColumnDeclaration(name: "table_name",  type: .text, nullable: false),
                ColumnDeclaration(name: "row_key",     type: .text, nullable: false),
                ColumnDeclaration(name: "event",       type: .text, nullable: false),
                ColumnDeclaration(name: "values",      type: .blob, nullable: true),
                // LEGACY 40-bit packed HLC. Kept for additive-migration safety;
                // hlc_wire is authoritative.
                ColumnDeclaration(name: "hlc",         type: .int,  nullable: false,
                                  defaultValue: .int(0)),
                ColumnDeclaration(name: "enqueued_at", type: .text, nullable: false),
                retryCountDecl,
                isParkDecl,
                columnHLCsDecl,
                hlcWireDecl,
            ],
            primaryKey: ["id"]
        )

        // _ck_change_token schema (consolidated from TokenStore.swift, v3):
        //   zone_name  — sole primary key; one row per CloudKit zone.
        //   token      — NSKeyedArchiver blob of a CKServerChangeToken.
        //   updated_at — ISO8601 wall-clock string for debugging.
        //                Date storage is TEXT (ISO8601) per schema invariants.
        let changeTokenDecl = TableDeclaration(
            name: changeTokenTable,
            columns: [
                ColumnDeclaration(name: "zone_name",  type: .text, nullable: false),
                ColumnDeclaration(name: "token",      type: .blob, nullable: false),
                ColumnDeclaration(name: "updated_at", type: .text, nullable: false),
            ],
            primaryKey: ["zone_name"]
        )

        // _ck_sync_meta_cols schema (v6 per-column HLC for fieldLevelLWW; v10 full-width):
        //   table_name    — application table name.
        //   primary_key   — row UUID as TEXT.
        //   column_name   — application column name.
        //   col_hlc_wire  — HLC.wireBytes(hlc), 16-byte BLOB. No bit-packing, so no
        //                   truncation is possible.
        //   col_hlc       — LEGACY 40-bit packed HLC (Int64), same layout as sync_hlc.
        //                   Kept because migrations are additive-only and never drop
        //                   a column. Not read or written; the SQL default of 0 applies.
        //                   See ColumnHLCStore.swift's file header.
        //                 col_hlc_wire is read and written by ColumnHLCStore and consulted
        //                 by ApplyInbound for the .fieldLevelLWW policy arm.
        let colHLCWireDecl = ColumnDeclaration(name: "col_hlc_wire", type: .blob, nullable: true)
        let syncMetaColsDecl = TableDeclaration(
            name: syncMetaColsTable,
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

        // _ck_pending_skew schema (v7 — schema-skew pending queue):
        //   id             — UUID primary key assigned at enqueue time.
        //   table_name     — application table the record belongs to.
        //   row_key        — UUID as TEXT (primary key of the application row).
        //   schema_version — schemaVersion from the wire record (sender's version).
        //                    INT, not Bool, per schema invariants.
        //   received_at    — ISO8601 wall-clock TEXT for oldest-eviction ordering.
        //                    Date storage is TEXT (ISO8601) per schema invariants.
        //   payload        — JSON-encoded SyncRecord (full wire format; round-trips
        //                    through SyncWireJSON.decode(SyncRecord.self, from:)).
        let pendingSkewDecl = TableDeclaration(
            name: pendingSkewTable,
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

        // _ck_device_identity schema (v9):
        //   id          — fixed sentinel TEXT key; always "self" for this device/estate.
        //   device_uuid — stable device UUID as TEXT (UUID.uuidString). Generated once
        //                 on first enable() for this device/estate pair.
        //   slot        — the HLC node-ID slot (1–15) claimed via CloudKit CAS by
        //                 SlotClaimOperation. INT, not Bool, per schema invariants.
        //   epoch       — epoch counter matching the registry record; bumped when the
        //                 slot is evicted and reclaimed. Starts at 1 on first mint.
        //                 INT64 range; default 1.
        //   claimed_at  — ISO8601 wall-clock TEXT when this slot/epoch was first
        //                 claimed. DATE STORAGE INVARIANT: TEXT ISO8601, never REAL.
        //
        // The v8 → v9 migration uses .createTable with IF NOT EXISTS, so a device
        // that already has the table advances the counter without recreating it.
        let deviceIdentityDecl = TableDeclaration(
            name: deviceIdentityTable,
            columns: [
                // Fixed sentinel key — always "self" for this device.
                ColumnDeclaration(name: "id",          type: .text, nullable: false),
                // Device UUID as a TEXT string (UUID.uuidString).
                ColumnDeclaration(name: "device_uuid", type: .text, nullable: false),
                // Slot number 1–15 stored as Int64.
                ColumnDeclaration(name: "slot",        type: .int,  nullable: false),
                // Epoch counter; starts at 1 on first mint.
                ColumnDeclaration(name: "epoch",       type: .int,  nullable: false,
                                  defaultValue: .int(1)),
                // DATE STORAGE INVARIANT: TEXT ISO8601, never REAL.
                // Storing as unix float would lose sub-second precision
                // and prevent human readability in DB browsers.
                ColumnDeclaration(name: "claimed_at",  type: .text, nullable: false),
            ],
            primaryKey: ["id"]
        )

        // Secondary index on _ck_outbox(table_name, row_key).
        //
        // WHY this index:
        // OutboxStore.append issues a WHERE (table_name = ?, row_key = ?) query per
        // write to detect an existing entry for coalescing. Without an index, the
        // storage engine scans every row in _ck_outbox on each append. With this
        // composite index, the coalescing lookup becomes an O(log N) seek instead
        // of O(N) scan — meaningful at large outbox sizes (hot-row workloads,
        // offline accumulation).
        //
        // Declared in SchemaDeclaration.indices (not inside TableDeclaration) so the
        // backend emits CREATE INDEX IF NOT EXISTS at open(schema:) time for fresh
        // installs. The v7→v8 migration adds it for devices already deployed.
        let outboxTableRowIndex = IndexDeclaration(
            name: "idx_ck_outbox_table_row",
            table: outboxTable,
            columns: ["table_name", "row_key"]
        )

        let outboundFenceDecl = TableDeclaration(
            name: outboundFenceTable,
            columns: [
                ColumnDeclaration(name: "table_name", type: .text, nullable: false),
                ColumnDeclaration(name: "row_key", type: .text, nullable: false),
            ],
            primaryKey: ["table_name", "row_key"]
        )

        return SchemaDeclaration(
            kitID: "ConvergenceKit",
            version: 11,
            tables: [syncMetaDecl, outboxDecl, changeTokenDecl, syncMetaColsDecl,
                     pendingSkewDecl, deviceIdentityDecl, outboundFenceDecl],
            indices: [outboxTableRowIndex],
            migrations: [
                // v1 → v2: add durable outbox table.
                // The tables array handles fresh installs (v0 → v11) via IF NOT EXISTS.
                Migration(fromVersion: 1, toVersion: 2, operations: [
                    .createTable(outboxDecl),
                ]),
                // v2 → v3:
                //   - Add the _ck_change_token table. createTable is IF NOT EXISTS, so
                //     a device that already has the table advances this counter only.
                //   - Add retry_count and is_parked to _ck_outbox.
                Migration(fromVersion: 2, toVersion: 3, operations: [
                    .createTable(changeTokenDecl),
                    .addColumn(table: outboxTable, column: retryCountDecl),
                    .addColumn(table: outboxTable, column: isParkDecl),
                ]),
                // v3 → v6: field-level LWW support (B-8).
                //   - Add _ck_sync_meta_cols table (per-column HLC side table).
                //   - Add column_hlcs blob to _ck_outbox (sender stamps column HLCs
                //     at capture time; push path passes them to CKRecordMapping).
                // No migration starts at v4 or v5. This step skips them, and devices
                // at v3 advance to v6 through it.
                Migration(fromVersion: 3, toVersion: 6, operations: [
                    .createTable(syncMetaColsDecl),
                    .addColumn(table: outboxTable, column: columnHLCsDecl),
                ]),
                // v6 → v7: schema-skew pending queue.
                //   - Add _ck_pending_skew table. Holds future-schema records
                //     from pull cycles until a schema update makes them applicable.
                //     Cap at 512 entries (Playground Rule 8 relief valve);
                //     oldest entries evicted by PendingSkewQueue.evictIfNeeded.
                Migration(fromVersion: 6, toVersion: 7, operations: [
                    .createTable(pendingSkewDecl),
                ]),
                // v7 → v8: secondary index on _ck_outbox(table_name, row_key).
                //   Devices at v7 receive the index here; fresh installs get it from
                //   SchemaDeclaration.indices above.
                Migration(fromVersion: 7, toVersion: 8, operations: [
                    .addIndex(outboxTableRowIndex),
                ]),
                // v8 → v9: fold _ck_device_identity into CKSideSchema.
                //   createTable is IF NOT EXISTS: a device that already has the table
                //   advances the version counter without recreating it.
                Migration(fromVersion: 8, toVersion: 9, operations: [
                    .createTable(deviceIdentityDecl),
                ]),
                // v9 → v10: full-width HLC persistence for every carrier.
                //   Adds `col_hlc_wire` to _ck_sync_meta_cols, `sync_hlc_wire` to
                //   _ck_sync_meta, and `hlc_wire` to _ck_outbox. Each legacy packed
                //   column holds the same defect: a 40-bit-truncated value compared
                //   against a lossless one, which let a last-arriving stale write win
                //   regardless of true HLC order. See the ColumnHLCStore.swift,
                //   SyncMetaStore.swift and OutboxEntry.swift file headers for the
                //   per-carrier detail.
                //
                //   `col_hlc_wire` and `hlc_wire`: these tables were added after
                //   v1.0.33 and hold no shipped rows. addColumn leaves existing rows'
                //   new column NULL. ColumnHLCStore.readAll and OutboxStore.decodeRow
                //   treat a NULL wire column as never observed under full-width
                //   tracking. That self-heals, and no backfill is needed: the
                //   untruncated physicalTime was never persisted before v10.
                //
                //   `sync_hlc_wire` (_ck_sync_meta): this migration only adds the nullable
                //   column, like the other two; a NULL wire reads as no HLC.
                Migration(fromVersion: 9, toVersion: 10, operations: [
                    .addColumn(table: syncMetaColsTable, column: colHLCWireDecl),
                    .addColumn(table: syncMetaTable, column: syncHLCWireDecl),
                    .addColumn(table: outboxTable, column: hlcWireDecl),
                ]),
                // Prospective fences start empty; existing queue and HLC data stay intact.
                Migration(fromVersion: 10, toVersion: 11, operations: [
                    .createTable(outboundFenceDecl),
                ]),
            ]
        )
    }()
}
