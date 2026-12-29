// DrawerStore+VagueTier.swift
//
// Vague-tier helpers: lineage guard, representation marks and the
// vault-class floor.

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
    /// Refuse a lineage containing any currently believed drawer in the supplied
    /// transaction. Historical-only lineages have no predecessor for consolidation.
    static func requireNoLivingDrawerInLineage(_ lineageID: UUID, rows: any RowStore) async throws {
        guard try await rows.query(
            table: "drawers",
            where: .and([
                .idEq(Column(table: "drawers", name: "lineageID"), lineageID),
                DeclaredStateRaws.membership(Column(table: "drawers", name: "g_state_cluster"),
                                             DeclaredStateRaws.currentlyBelieved)
            ]),
            orderBy: [], limit: 1, offset: nil, columns: ["id"]
        ).isEmpty else {
            throw LocusKitError.invalidContent(
                "consolidation into a lineage that already holds a living drawer; fold-in is the only supersession of a vague item")
        }
    }

    /// Each drawer's `(operationalBitmap, addedBy)`, read through `rows` (the
    /// consolidation's or fold-in's transaction), in `ids` order: the
    /// vault-class floor's inputs (`requireInheritedVaultClass`). Throws
    /// `drawerNotFound` for a drawer that is gone. Reading inside the
    /// transaction that commits keeps the floor on the marks the commit is
    /// built on, and, where bit 21 is written back, every bit a peer set
    /// before it opened, bit 31 `everAccepted` above all (LOCUSKIT_SPEC §
    /// operationalBitmap bit 31: everAccepted).
    static func operationalBitmapsAndActors(_ ids: [String],
                                                    rows: any RowStore) async throws -> [(Int64, String)] {
        var marks: [(Int64, String)] = []
        for id in ids {
            guard let row = try await LocusID.preferredRow(table: "drawers", id: id, rows: rows,
                columns: ["operationalBitmap", "addedBy"]) else {
                throw LocusKitError.drawerNotFound(id: id)
            }
            marks.append((int64(row["operationalBitmap"]), string(row["addedBy"])))
        }
        return marks
    }

    /// OR `representedByVague` (bit 21) into each constituent's bitmap as read
    /// in the same transaction (`operationalBitmapsAndActors`), through `rows`.
    static func markRepresentedByVague(_ ids: [String], current: [Int64], rows: any RowStore) async throws {
        for (cid, op) in zip(ids, current) {
            guard let row = try await LocusID.preferredRow(table: "drawers", id: cid, rows: rows,
                columns: ["id"]) else { throw LocusKitError.drawerNotFound(id: cid) }
            _ = try await rows.update(
                table: "drawers",
                values: ["operationalBitmap": .bitmap(op | DrawerFeatureFlags.representedByVague.rawValue)],
                where: .eq(Column(table: "drawers", name: "id"), .text(Self.string(row["id"]))) // id-binding: stored-row key
            )
        }
    }

    /// Refuse a derived (vague) drawer that lacks the vault-class bit 30 when
    /// any input (operational bitmap, actor) is vault-sourced: bit 30 or the
    /// vault-import rule (LOCUSKIT_SPEC § operationalBitmap bit 30, derived
    /// drawers).
    static func requireInheritedVaultClass(_ derived: Int64, inputs: [(Int64, String)]) throws {
        let vault = DrawerFeatureFlags.isVaultClass.rawValue
        if derived & vault == 0,
           inputs.contains(where: { VaultImportRule.isVaultSourced(operationalBitmap: $0.0, addedBy: $0.1) }) {
            throw LocusKitError.invalidContent(
                "a vague drawer built from a vault-class drawer must carry isVaultClass (bit 30)")
        }
    }
}
