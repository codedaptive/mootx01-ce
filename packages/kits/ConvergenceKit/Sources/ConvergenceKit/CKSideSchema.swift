// CKSideSchema.swift
//
// ensure(storage:) opens one declaration for all _ck_* tables. Only
// ConvergenceKitSchemaMigrations.upgradeConvergenceKitSchema(storage:admission:)
// runs the hops for older stores.
//
// Side tables by version:
//   v1  — _ck_sync_meta: LWW row-HLC per-record metadata (CloudKit pull).
//   v2  — _ck_outbox: durable outbound queue.
//   v3  — _ck_change_token: persisted CloudKit server change token.
//         _ck_outbox gains retry_count and is_parked.
//   v6  — _ck_sync_meta_cols: per-column HLC side table for fieldLevelLWW (B-8).
//         _ck_outbox gains column_hlcs (JSON-encoded ColumnHLCMap).
//   v7  — _ck_pending_skew: schema-skew pending queue.
//   v8  — idx_ck_outbox_table_row: secondary index on _ck_outbox(table_name, row_key).
//         OutboxStore.append's coalescing lookup is an index seek, not a scan.
//   v9  — _ck_device_identity: device-slot registry.
//   v10 — full-width HLC persistence for every HLC carrier (see below).
//   v11 — _ck_outbound_fence: permanent prospective outbound erasure fences.
//
// v10 — WHY EVERY CARRIER MOVES TOGETHER:
// Each legacy packed column holds a 40-bit-truncated HLC. A column-only fix
// would regress CloudKit deletes: the row-grain tombstone HLC would stay
// truncated while the column HLCs became full-width, so edit-beats-delete
// would compare values of different widths. Every carrier therefore persists
// HLC.wireBytes, the 16-byte lossless format in HLC.swift, reused verbatim
// rather than reinvented per carrier:
//   - _ck_sync_meta_cols gains col_hlc_wire (BLOB).
//   - _ck_sync_meta gains sync_hlc_wire (BLOB).
//   - _ck_outbox gains hlc_wire (BLOB).
// The legacy Int64 columns stay in the schema under the additive-only policy.
// Runtime readers use wire columns; nothing reads sync_hlc. See the
// ColumnHLCStore.swift, SyncMetaStore.swift and OutboxEntry.swift file headers
// for the per-carrier detail.
//
// Versions 4 and 5 have no migration of their own. The v3 → v6 step skips
// them, and the version counter need not be contiguous.

import Foundation
import PersistenceKit

// MARK: - CKSideSchema

/// Namespace for ConvergenceKit's consolidated side-table schema.
///
/// The public entry point is schema-only `ensure(storage:)`, alongside table name
/// constants. The full `SchemaDeclaration` is not public: callers ensure the
/// schema through the public function. It is `package` so that the Swift
/// Federation engine can attach it read-only with `openExisting(schema:)` before
/// it purges CloudKit's parked outbox entries (CONVERGENCEKIT_SPEC B-12).
public enum CKSideSchema {

    // MARK: - Table name constants

    /// Side table that persists per-row sync HLC for the `lastWriterWinsByHLC`
    /// conflict policy. The CloudKit pull path writes here after every winning
    /// apply so that the next inbound can compare HLCs without reading the
    /// application row itself.
    public static let syncMetaTable = "_ck_sync_meta"

    /// Durable outbound queue. Entries are appended by the observer and
    /// confirmed (deleted) by PushCycle only after the transport reports
    /// per-record success. Process death or transport failure leaves entries
    /// here; they are drained on the next enable() and pushed in the next push
    /// cycle. Added in v2. The retry_count and is_parked columns were added in
    /// v3, and column_hlcs in v6.
    public static let outboxTable = "_ck_outbox"

    /// Permanent outbound fences keyed by application table and lowercase UUID text.
    /// Added in v11; callers fence inside their erasure transaction after ensuring
    /// this declaration on the same storage instance.
    public static let outboundFenceTable = "_ck_outbound_fence"

    /// Persisted CKServerChangeToken per CloudKit zone. Populated after every
    /// successful pull so the next process launch resumes from where the
    /// previous one left off rather than re-pulling the full zone.
    /// Added in v3. The read and write helpers stay in TokenStore.swift; the
    /// schema declaration lives in CKSideSchema.
    public static let changeTokenTable = "_ck_change_token"

    /// Per-column HLC side table for the `fieldLevelLWW` conflict policy.
    ///
    /// Schema: (table_name TEXT, primary_key TEXT, column_name TEXT,
    ///          col_hlc_wire BLOB, col_hlc INT [legacy, not read]);
    ///          PRIMARY KEY (table_name, primary_key, column_name).
    ///
    /// One row per (table, row, column) triple. Populated by ColumnHLCStore
    /// after every winning fieldLevelLWW apply. Consulted by the inbound apply
    /// path to determine which columns from the incoming record should overwrite
    /// local state. Added in v6. Gained the full-width `col_hlc_wire` BLOB
    /// (`HLC.wireBytes`) in v10. See ColumnHLCStore.swift's file header for why.
    public static let syncMetaColsTable = "_ck_sync_meta_cols"

    /// Pending-skew queue for future-schema records.
    ///
    /// Schema: (id UUID PK, table_name TEXT, row_key TEXT,
    ///          schema_version INT, received_at TEXT, payload BLOB).
    ///
    /// One row per held record. Populated by PendingSkewQueue.enqueue when
    /// a pull receives a record whose schemaVersion > manifest.schemaVersion.
    /// Drained by SkewReplay.drainReady at enable() time when schema_version
    /// equals the newly-enabled manifest version. Added in v7.
    public static let pendingSkewTable = "_ck_pending_skew"

    /// Device-slot registry side table. Persists this device's
    /// (deviceUUID, slot, epoch, claimedAt) sync identity per estate.
    ///
    /// Schema: (id TEXT PK, device_uuid TEXT, slot INT, epoch INT,
    ///          claimed_at TEXT); single row keyed by the sentinel "self".
    ///
    /// Read/write helpers live in DeviceIdentityStore+ReadWrite.swift; only
    /// the schema declaration lives in CKSideSchema. Added in v9.
    public static let deviceIdentityTable = "_ck_device_identity"
}
