// DrawerStore+addAssociation.swift
//
// `addAssociation`: Insert an association.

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
    /// Insert an association. The edge endpoints and `addedBy` are required
    /// (mirroring `addTunnel`), and the lattice anchor is required per
    /// cookbook §2.7 (I-16): an empty `udcCode` is rejected with
    /// `LocusKitError.invalidContent` before the insert, mirroring
    /// `addProposal`.
    ///
    /// INSERT-OR-IGNORE semantics: if an association with
    /// the same (sourceWing, sourceRoom, sourceDrawerId, targetWing,
    /// targetRoom, targetDrawerId, label) already exists, the insert is
    /// silently swallowed and this method returns successfully. The
    /// existing edge is left unchanged. This prevents VectorSimilaritySignal
    /// (and any other caller) from accumulating duplicate edges on every
    /// 300-second pass.
    public func addAssociation(_ a: Association) async throws {
        try Self.validateNonEmpty(a.sourceWing, label: "sourceWing")
        try Self.validateNonEmpty(a.sourceRoom, label: "sourceRoom")
        try Self.validateNonEmpty(a.targetWing, label: "targetWing")
        try Self.validateNonEmpty(a.targetRoom, label: "targetRoom")
        try Self.validateNonEmpty(a.label, label: "label")
        try Self.validateNonEmpty(a.addedBy, label: "addedBy")
        try Self.validateNonEmpty(a.latticeAnchor.udcCode, label: "latticeAnchor.udcCode")
        do {
            _ = try await storage.rowStore.insert(
                table: "associations", values: Self.associationValues(a))
        } catch StorageError.duplicateKey {
            // Natural-key uniqueness constraint (v10) blocked a duplicate
            // edge insert — the association already exists. Treat as a
            // successful no-op: the caller's intent (ensure this edge
            // exists) is satisfied by the existing row.
            return
        }
    }

    private static func associationValues(_ a: Association) -> [String: TypedValue] {
        [
            "id": .text(a.id),
            "sourceWing": .text(a.sourceWing),
            "sourceRoom": .text(a.sourceRoom),
            "sourceDrawerId": a.sourceDrawerId.map { TypedValue.text($0) } ?? .null,
            "targetWing": .text(a.targetWing),
            "targetRoom": .text(a.targetRoom),
            "targetDrawerId": a.targetDrawerId.map { TypedValue.text($0) } ?? .null,
            "label": .text(a.label),
            "addedBy": .text(a.addedBy),
            "filedAt": .timestamp(a.filedAt),
            "tombstonedAt": a.tombstonedAt.map { TypedValue.timestamp($0) } ?? .null,
            "removedByBatch": a.removedByBatch.map { TypedValue.text($0) } ?? .null,
            "udcCode": .text(a.latticeAnchor.udcCode),
            "udcFacets": a.latticeAnchor.udcFacets.map { TypedValue.text($0) } ?? .null,
            "wikidataQID": a.latticeAnchor.wikidataQID.map { TypedValue.text($0) } ?? .null,
            "wikidataQidsSecondary": a.latticeAnchor.wikidataQidsSecondary.map { TypedValue.text($0) } ?? .null,
            "adjectiveBitmap": .bitmap(a.adjectiveBitmap),
            "operationalBitmap": .bitmap(a.operationalBitmap),
            "provenanceBitmap": .bitmap(a.provenanceBitmap)
        ]
    }
}
