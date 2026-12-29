import Foundation

/// Declarative configuration for a sync session. The consumer
/// declares which PersistenceKit tables sync to which zone with
/// which conflict policies.
///
/// ## Not Codable
///
/// `SyncManifest` is NOT `Codable`. The `postApplyIntegrityHook` closure
/// cannot be serialised, so the whole struct cannot synthesise `Codable`
/// conformance. `SyncManifest` is a local configuration object — it is
/// passed to `SyncEngine.enable(manifest:storage:)` and is never transmitted
/// over the wire. Only `SyncRecord` is the wire format.
///
/// For cross-port conformance tests, encode the `SyncedTable` array directly,
/// or test the `SyncRecord` wire format (which remains `Codable`).
public struct SyncManifest: Sendable {
    /// Local owning-domain export policy. Rechecked before encoding cached payloads.
    public var outboundAuthorizer: (any OutboundSyncAuthorizing)? = nil
    public let kitID: String
    public let schemaVersion: Int
    public let zoneIdentifier: String
    public let tables: [SyncedTable]

    /// Columns to route through `CKRecord.encryptedValues` (CloudKit only).
    /// Key: table name matching an entry in `tables`. Value: set of column names
    /// to encrypt. Empty default → every existing caller's behavior is byte-identical.
    /// Not wire-carried: this is a local CloudKit encoding directive, never transmitted
    /// in a SyncRecord. Columns in the `moot_sync_` namespace and tables starting
    /// with `_ck_` are rejected by `validateEncryptedColumns()`. Registry columns
    /// stay plaintext.
    public let encryptedContentColumns: [String: Set<String>]

    /// HLC wire representation for this zone's CKRecord data (CloudKit only).
    ///
    /// Controls how `CKRecordMapping` encodes and decodes the row-level
    /// `moot_sync_hlc` field, tombstone HLC, and `TypedValue.hlc` columns.
    ///
    /// Default is `.legacyPacked`, so every existing manifest and caller keeps
    /// byte-identical behavior without any code change. Fulcrum's v2 zone opts in
    /// to `.fullWidthV2` for lossless HLC transport.
    ///
    /// Not wire-carried: this is a local CloudKit encoding directive that
    /// stays in the manifest. `SyncRecord` / federation wire format is
    /// always full-width (`PackedHLC`) and is unaffected by this field.
    public let hlcWireRepresentation: HLCWireRepresentation
    /// New zones may scope CloudKit IDs by table because related tables can share a PK.
    /// Legacy zones retain UUID-only names. Federation already carries table identity.
    public let tableScopedRecordIDs: Bool

    /// Optional callback invoked once per pull batch AFTER all
    /// inbound records have been applied. Use it to restore cross-row or
    /// cross-table structural invariants that row-grain conflict policies
    /// cannot maintain (Playground Rule 3).
    ///
    /// **Invocation contract:**
    /// - Called once per pull cycle, after ALL records in the batch apply.
    /// - NOT called when the batch applied zero records (empty-batch rule).
    /// - A throw is logged and counted as ONE additional conflict in the
    ///   `SyncReceipt`; it does NOT abort the pull cycle.
    /// - Writes made through `AppliedBatch.storage` use the non-sync-tagged
    ///   paths (`upsert`, `insert`, `delete`), so they carry `origin == .local`
    ///   and flow into the outbox — hook-originated repairs ship to peers on
    ///   the next push cycle (invariant: hook-writes-must-ship).
    ///
    /// **Atomicity caveat:** the hook runs after the batch applies, outside any
    /// containing transaction. Design hooks to be idempotent (safe to re-run).
    ///
    /// Not `Codable` — closures cannot be serialised; set at construction only.
    public var postApplyIntegrityHook: (@Sendable (AppliedBatch) async throws -> Void)?

    /// Optional must-succeed boundary invoked after inbound rows and the
    /// non-fatal integrity hook have run, but before the CloudKit change cursor
    /// and successful-pull state are committed.
    ///
    /// Use this when accepting a transport batch requires a second durable,
    /// semantic operation. A throw aborts the pull cycle before cursor
    /// advancement, so the same CloudKit changes are offered again on the next
    /// pull. The callback is not invoked for an empty batch.
    ///
    /// The barrier guards both inbound routes. It runs on the pull path over
    /// the pulled batch, and on the schema-skew replay path in `enable()` over
    /// the records replayed from `_ck_pending_skew`. On replay a throw retains
    /// the queue entries and fails `enable()`, so the same held records are
    /// offered to the barrier again on the next `enable()`.
    ///
    /// The row writes have already happened and are not rolled back. Callers
    /// must therefore make this callback idempotent. This differs deliberately
    /// from `postApplyIntegrityHook`, whose failures remain non-fatal conflicts.
    ///
    /// CloudKit-only execution directive; not wire-carried or `Codable`.
    public var postApplyCommitBarrier: (@Sendable (AppliedBatch) async throws -> Void)?

    public init(
        kitID: String,
        schemaVersion: Int,
        zoneIdentifier: String,
        tables: [SyncedTable],
        encryptedContentColumns: [String: Set<String>] = [:],
        // Default is legacyPacked so every existing manifest and caller
        // stays byte/behavior-identical without any code change. Opt in
        // to fullWidthV2 only for zones explicitly designed for lossless
        // HLC transport (Fulcrum v2 zone). The parameter must be set at
        // construction; it is not inferred from schemaVersion because
        // existing schemaVersion-2/3 callers already use the default representation
        // (see HLCWireRepresentation doc for details).
        hlcWireRepresentation: HLCWireRepresentation = .legacyPacked,
        tableScopedRecordIDs: Bool = false,
        postApplyIntegrityHook: (@Sendable (AppliedBatch) async throws -> Void)? = nil,
        postApplyCommitBarrier: (@Sendable (AppliedBatch) async throws -> Void)? = nil
    ) {
        self.kitID = kitID
        self.schemaVersion = schemaVersion
        self.zoneIdentifier = zoneIdentifier
        self.tables = tables
        self.encryptedContentColumns = encryptedContentColumns
        self.hlcWireRepresentation = hlcWireRepresentation
        self.tableScopedRecordIDs = tableScopedRecordIDs
        self.postApplyIntegrityHook = postApplyIntegrityHook
        self.postApplyCommitBarrier = postApplyCommitBarrier
    }

    /// Validate `encryptedContentColumns` entries before use.
    /// Rejects ConvergenceKit wire-metadata columns and `_ck_*`
    /// tables (registry tables that must stay plaintext).
    /// Called by `CloudKitStateActor.enable()` before any zone setup. Tests call it directly.
    public func validateEncryptedColumns() throws {
        for (table, columns) in encryptedContentColumns {
            if table.hasPrefix("_ck_") {
                throw SyncError.encodingFailure(
                    detail: "encryptedContentColumns: '\(table)' is a registry table (_ck_*) and must stay plaintext"
                )
            }
            for column in columns {
                if SyncMetadataField.isReserved(column) {
                    throw SyncError.encodingFailure(
                        detail: "encryptedContentColumns: column '\(column)' in '\(table)' is a reserved sync-metadata field"
                    )
                }
            }
        }
    }

    public func table(named name: String) -> SyncedTable? {
        tables.first { $0.name == name }
    }
}
