// DrawerStore+appendEncodeCompleteMarker.swift
//
// `appendEncodeCompleteMarker`: Append an encode-completion audit marker: one event per encode
// drain unit, anchored on the unit's first drawer, recording when that unit's background encode

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Append an encode-completion audit marker: one event per encode drain
    /// unit, anchored on the unit's first drawer, recording when that unit's
    /// background encode work finished (A2).
    ///
    /// Capture supplies a start timestamp but nothing supplied an end, so
    /// INGEST time (write-ack to encode-idle) could not be derived from the
    /// audit log. A production
    /// single write is its own drain unit, so the marker is exact per-row;
    /// a bulk pass emits ONE marker carrying `rows=N`, giving throughput.
    ///
    /// Shape follows the `setSubject` precedent exactly: an informational
    /// event with `beforeBitmaps == afterBitmaps`, appended directly to the
    /// audit log WITHOUT `AuditGate.admit` — the gate governs bitmap
    /// mutations, and this event mutates nothing. The `reason` column
    /// carries the machine-parseable payload (`session=<id> rows=<n>`),
    /// which needs no schema change and propagates through observer sync
    /// like every other audit row (G-Set CRDT).
    ///
    /// An absent drawer row is a silent no-op, as `setSubject` is: the drawer
    /// may have been expunged between
    /// encode completion and the marker write, and a marker must never
    /// fail the drain worker.
    ///
    /// - Parameters:
    ///   - drawerId: The FIRST drawer id of the drain unit — the event's
    ///     row anchor. The remaining rows of the unit are represented by
    ///     the count, not by per-row events.
    ///   - rowCount: Number of rows the drain unit encoded (`rows=N`).
    ///   - unitSessionID: The queue session id that tagged the drain unit's
    ///     batch claim (`session=<id>`), bracketing the unit end-to-end.
    ///   - completedAt: Wall-clock completion time, passed in by the drain
    ///     worker (the process boundary where "now" legitimately enters).
    public func appendEncodeCompleteMarker(
        drawerId: String,
        rowCount: Int,
        unitSessionID: String,
        at completedAt: Date
    ) async throws {
        try Self.validateNonEmpty(drawerId, label: "drawerId")
        try Self.validateNonEmpty(unitSessionID, label: "unitSessionID")
        let rowUuid = try Self.requireUuid(drawerId, label: "drawerId")
        let nowMillis = EpochMillis.from(completedAt)
        let stamp = try hlc.stamp(now: nowMillis)
        let estate = estateUuid
        try await sourceTransaction(isolation: .serializable, now: completedAt) { txn in
            let row = try await LocusID.preferredRow(table: "drawers", id: drawerId, rows: txn.rowStore)
            guard let row else { return }
            let bitmaps = (
                adjective: Self.int64(row["adjectiveBitmap"]),
                operational: Self.int64(row["operationalBitmap"]),
                provenance: Self.int64(row["provenance"])
            )
            let anchor = SubstrateTypes.LatticeAnchor.udc(Self.string(row["udcCode"]))
            let event = AuditEvent(
                estateUuid: estate,
                rowId: rowUuid,
                hlc: stamp,
                verb: Self.encodeCompleteVerb,
                beforeBitmaps: bitmaps,
                afterBitmaps: bitmaps,
                beforeLatticeAnchor: anchor,
                afterLatticeAnchor: anchor,
                actor: Self.encodeWorkerActor,
                reason: "session=\(unitSessionID) rows=\(rowCount)")
            try await txn.auditLog.append(event)
        }
    }
}
