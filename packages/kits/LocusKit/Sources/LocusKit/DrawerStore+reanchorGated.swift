// DrawerStore+reanchorGated.swift
//
// `reanchorGated`: the gated reanchor of a drawer under a new parent.
// `reanchorGated` is one function of 136 lines with its doc comment; with this
// header and the imports the file passes 150 lines, and the function stays whole
// under the small-files conversion's no-logic-change rule.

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
    /// Reanchor a drawer: update the row's placement columns (`room` and/or
    /// lattice anchor columns), emitting one sealed audit event for the move.
    ///
    /// Routes through `AuditGate.admit` with `verb: .mutate`, a self-loop on
    /// active, pending, contested and accepted; every other state, including
    /// withdrawn, is refused. No `RowVerb.reanchor` case exists. The anchor delta
    /// is expressed via `priorLatticeAnchor` ≠ `afterLatticeAnchor`. The three
    /// bitmaps are read and passed as-is (unchanged by a reanchor). All column
    /// writes and the audit event append occur in the same transaction.
    ///
    /// Throws:
    ///   - `LocusKitError.drawerNotFound(id:)` when the row is absent.
    ///   - `LocusKitError.invalidContent(...)` when the gate rejects the write.
    public func reanchorGated(
        drawerId: String,
        toRoom: String? = nil,
        toWing: String? = nil,
        toLattice: LatticeAnchor? = nil,
        changedBy: String,
        reason: String? = nil,
        now: Date,
        validation: (@Sendable (StorageRow, any RowStore) async throws -> Bool)? = nil
    ) async throws {
        try Self.validateNonEmpty(drawerId, label: "drawerId")
        try Self.validateNonEmpty(changedBy, label: "changedBy")

        let nowMillis = EpochMillis.from(now)
        let stamp = try hlc.stamp(now: nowMillis)
        let rowUuid = try Self.requireUuid(drawerId, label: "drawerId")
        let estate = estateUuid
        let vocab = vocabulary

        try await sourceTransaction(isolation: .serializable, now: now) { txn in
            let row = try await LocusID.preferredRow(table: "drawers", id: drawerId, rows: txn.rowStore)
            guard let row else {
                throw LocusKitError.drawerNotFound(id: drawerId)
            }
            if let validation, !(try await validation(row, txn.rowStore)) {
                throw LocusKitError.invalidContent("reanchor source or accepted result changed")
            }
            let priorBitmap = Self.int64(row["adjectiveBitmap"])
            let priorOperational = Self.int64(row["operationalBitmap"])
            let priorProvenance = Self.int64(row["provenance"])
            let prior = BitmapFields(
                adjective: UInt64(bitPattern: priorBitmap),
                operational: UInt64(bitPattern: priorOperational),
                provenance: UInt64(bitPattern: priorProvenance)
            )
            let priorAnchor = SubstrateTypes.LatticeAnchor.udc(Self.string(row["udcCode"]))
            let afterAnchor: SubstrateTypes.LatticeAnchor
            if let newLattice = toLattice {
                afterAnchor = SubstrateTypes.LatticeAnchor.udc(newLattice.udcCode)
            } else {
                afterAnchor = priorAnchor
            }

            // Reanchor is a placement move, not a bitmap field edit. No
            // FieldWrites are needed — the gate records the anchor delta via
            // priorLatticeAnchor/afterLatticeAnchor and validates mutate as a
            // self-loop on active, pending, contested and accepted; every other
            // state is refused. Pass an empty writes array.
            let result = AuditGate.admit(
                estateUuid: estate,
                rowId: rowUuid,
                nounType: .drawer,
                verb: .mutate,
                prior: prior,
                priorLatticeAnchor: priorAnchor,
                writes: [],
                afterLatticeAnchor: afterAnchor,
                vocabulary: vocab,
                hlc: stamp,
                actor: changedBy,
                event: nil,
                reason: reason
            )
            let event: AuditEvent
            switch result {
            case .success(let e): event = e
            case .failure(let v):
                throw LocusKitError.invalidContent("reanchor rejected by gate: \(v)")
            }

            // Build the column update dictionary. Always update at least
            // the columns named in the event (bitmaps are unchanged, so the
            // write is idempotent there) plus any placement columns that changed.
            var updateValues: [String: TypedValue] = [:]
            if let newLattice = toLattice {
                updateValues["udcCode"] = .text(newLattice.udcCode)
                updateValues["udcFacets"] = newLattice.udcFacets.map { .text($0) } ?? .null
                updateValues["wikidataQID"] = newLattice.wikidataQID.map { .text($0) } ?? .null
                updateValues["wikidataQidsSecondary"] = newLattice.wikidataQidsSecondary.map { .text($0) } ?? .null
            }
            // reanchor resolves target wing/room names to a node
            // ID via NodeStore create-on-demand, then updates parent_node_id.
            if toRoom != nil || toWing != nil {
                let currentParentId = Self.string(row["parent_node_id"])
                let currentNames = try await self.resolveNodeNames(parentNodeIds: [currentParentId])
                let current = currentNames[currentParentId] ?? (wing: "", room: "")
                let resolvedWing = toWing ?? current.wing
                let resolvedRoom = toRoom ?? current.room
                // Create-on-demand via NodeStore over the same storage.
                let nodeStore = NodeStore(storage: self.storage)
                if let root = try await nodeStore.rootNode() {
                    let wingNode = try await nodeStore.createNode(
                        displayName: resolvedWing, parentId: root.id, now: now)
                    let roomNode = try await nodeStore.createNode(
                        displayName: resolvedRoom, parentId: wingNode.id, now: now)
                    // Chest placement (ADR-026, spec § 12): a moved drawer is
                    // filed by its content key under the target room.
                    // Adjective sensitivity, bits 6–11 of the adjective bitmap: the
                    // field the containment gate enforces (`SensitivityFilteredStorage`).
                    // An undeclared raw decodes to .secret, so it is filed hidden.
                    let movedSensitivity = AdjectiveSensitivity(rawValue: Int(
                        (Self.int64(row["adjectiveBitmap"]) >> 6) & 0x3F)) ?? .secret
                    let parentNodeId = try await nodeStore.placementParent(
                        roomId: roomNode.id, content: Self.string(row["content"]),
                        hidden: movedSensitivity == .restricted || movedSensitivity == .secret)
                    updateValues["parent_node_id"] = .text(parentNodeId.uuidString)
                }
            }

            if !updateValues.isEmpty {
                _ = try await txn.rowStore.update(
                    table: "drawers",
                    values: updateValues,
                    where: .eq(Column(table: "drawers", name: "id"), .text(Self.string(row["id"]))) // id-binding: stored-row key
                )
                // updateValues can include udcCode/wikidataQID (fingerprint
                // inputs) when toLattice is set — refresh unconditionally
                // rather than branching on which fields changed.
                try await refreshContentFingerprint(drawerId: drawerId, txn: txn)
            }
            try await txn.auditLog.append(event)
        }
    }
}
