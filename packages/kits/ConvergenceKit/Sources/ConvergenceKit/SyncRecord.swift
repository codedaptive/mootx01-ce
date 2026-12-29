// SyncRecord.swift
//
// Wire format for replicated row mutations.
//
// SyncRecord wraps a PersistenceKit TableChange with sync metadata
// (schema version, kit ID, HLC). The receiver decodes, validates
// schema and kit, and applies the change through its local
// PersistenceKit. A kit mismatch or an older schema refuses the record
// (SyncError.kitMismatch / .schemaMismatch). A newer schema is held in the
// pending-skew queue (PendingSkewQueue.swift). This layer has no retry queue.

import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// CI catches drift four ways. See packages/libs/Substrate{Types,
// Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes
import PersistenceKit

public struct SyncRecord: Sendable, Codable {
    public let table: String
    public let event: SyncEventKind
    public let rowKey: UUID
    public let values: SyncValueMap?
    public let hlc: PackedHLC
    public let schemaVersion: Int
    public let kitID: String
    /// Set to `true` when this record represents a delete tombstone.
    ///
    /// WHY a separate field instead of relying solely on `event == .delete`:
    /// the tombstone concept is distinct from the event kind in that it
    /// also signals that the deletion HLC must persist in the side table
    /// after the row is hard-deleted. An explicit flag
    /// keeps the semantics clear and matches the Rust wire format
    /// (`sync_deleted: Option<bool>`, omitted when nil — C-8 parity).
    ///
    /// Omitted (nil) in JSON when not a tombstone; decoded as nil when
    /// absent (Rust `#[serde(default)]` provides the same null default).
    public let syncDeleted: Bool?

    /// Per-column HLC map for the `fieldLevelLWW` conflict policy (B-8).
    ///
    /// WHY wire-carried (not receiver-derived):
    /// The sender knows exactly which columns were written and at which
    /// HLC. The receiver does not: it sees only the full row snapshot.
    /// Receivers must not fabricate column HLCs from the row-grain HLC —
    /// that would treat all columns as written simultaneously, erasing the
    /// finer-grained write ordering the protocol is designed to preserve.
    ///
    /// Nil when `conflictPolicy != .fieldLevelLWW` or when the sender does
    /// not support field-level LWW (backward-compat: treat as row-grain LWW).
    /// Omitted from JSON when nil (C-8 parity with Rust `skip_serializing_if`).
    public let columnHLCs: ColumnHLCMap?

    /// Explicit CodingKeys documenting the cross-port JSON contract.
    /// Rust serde renames match these exact strings (`rename_all = "camelCase"`
    /// plus explicit `rename = "kitID"` for the ID suffix convention).
    private enum CodingKeys: String, CodingKey {
        case table, event, rowKey, values, hlc, schemaVersion, kitID, syncDeleted, columnHLCs
    }

    public init(
        table: String,
        event: SyncEventKind,
        rowKey: UUID,
        values: SyncValueMap?,
        hlc: PackedHLC,
        schemaVersion: Int,
        kitID: String,
        syncDeleted: Bool? = nil,
        columnHLCs: ColumnHLCMap? = nil
    ) {
        self.table = table
        self.event = event
        self.rowKey = rowKey
        self.values = values
        self.hlc = hlc
        self.schemaVersion = schemaVersion
        self.kitID = kitID
        self.syncDeleted = syncDeleted
        self.columnHLCs = columnHLCs
    }

    public func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encode(table, forKey: .table)
        try container.encode(event, forKey: .event)
        try container.encode(rowKey, forKey: .rowKey)
        try container.encodeIfPresent(values, forKey: .values)
        try container.encode(hlc, forKey: .hlc)
        try container.encode(schemaVersion, forKey: .schemaVersion)
        try container.encode(kitID, forKey: .kitID)
        // Omit syncDeleted when nil — Rust serde `skip_serializing_if = "Option::is_none"` parity.
        try container.encodeIfPresent(syncDeleted, forKey: .syncDeleted)
        // Omit columnHLCs when nil — present only for fieldLevelLWW records.
        try container.encodeIfPresent(columnHLCs, forKey: .columnHLCs)
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        table = try container.decode(String.self, forKey: .table)
        event = try container.decode(SyncEventKind.self, forKey: .event)
        rowKey = try container.decode(UUID.self, forKey: .rowKey)
        values = try container.decodeIfPresent(SyncValueMap.self, forKey: .values)
        hlc = try container.decode(PackedHLC.self, forKey: .hlc)
        schemaVersion = try container.decode(Int.self, forKey: .schemaVersion)
        kitID = try container.decode(String.self, forKey: .kitID)
        // Absent in JSON from older peers — defaults to nil (not a tombstone).
        syncDeleted = try container.decodeIfPresent(Bool.self, forKey: .syncDeleted)
        // Absent when sender does not support fieldLevelLWW — backward compat.
        columnHLCs = try container.decodeIfPresent(ColumnHLCMap.self, forKey: .columnHLCs)
    }
}
