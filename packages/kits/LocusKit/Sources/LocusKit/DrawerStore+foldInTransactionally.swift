// DrawerStore+foldInTransactionally.swift
//
// `foldInTransactionally`: the vague tier's fold-in write.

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
    /// Fold-in reconsolidation (§5.1): capture a regenerated vague
    /// version in the SAME lineage as the prior vague item, superseding it —
    /// the ONE legitimate supersession in the consolidation design (§3.3:
    /// supersession applies to vague items' own lineages, exclusively).
    ///
    /// One serializable source transaction carries: the v2 capture, the
    /// `supersedes` tunnels to the prior and every active/contested sibling,
    /// the `_consolidated_from` tunnels to the FULL enlarged constituent set,
    /// and the `representedByVague` bit on every constituent (idempotent OR).
    /// The prior flips first, then siblings by filedAt DESC and id DESC. A pending
    /// sibling refuses before any write; accepted siblings stay. Every flip and
    /// tunnel carries the call's actor/now and the fold-in reconsolidation reason
    /// belongs to each flip's sealed audit. The gate admits an active, contested
    /// or accepted prior; any refusal or failure rolls every source write back.
    ///
    /// Preconditions (thrown, not trapped): `vagueV2` carries `isVague`,
    /// shares `priorVagueID`'s lineage (the caller regenerates content and
    /// levels), the enlarged set still meets D5, and `vagueV2` carries the
    /// vault-class bit 30 when the prior vague item or any constituent is
    /// vault-sourced (bit 30 or the vault-import rule; LOCUSKIT_SPEC
    /// § operationalBitmap bit 30, derived drawers).
    public func foldInTransactionally(
        vagueV2: Drawer,
        priorVagueID: String,
        enlargedConstituentIDs: [String],
        addedBy: String,
        now: Date
    ) async throws {
        let startTs = Date().timeIntervalSince1970
        guard (vagueV2.operationalBitmap & DrawerFeatureFlags.isVague.rawValue) != 0 else {
            throw LocusKitError.invalidContent(
                "vagueV2 must have isVague (bit 20) set before foldInTransactionally")
        }
        guard enlargedConstituentIDs.count >= 3 else {
            throw LocusKitError.invalidContent(
                "fold-in requires at least 3 constituents (D5); got \(enlargedConstituentIDs.count)")
        }
        // Prior vague row: must exist, must be vague, must share the lineage.
        let priorRow = try await LocusID.preferredRow(table: "drawers", id: priorVagueID, rows: storage.rowStore)
        guard let priorRow else {
            throw LocusKitError.drawerNotFound(id: priorVagueID)
        }
        let prior = try Self.drawerFromRow(priorRow)
        guard (prior.operationalBitmap & DrawerFeatureFlags.isVague.rawValue) != 0 else {
            throw LocusKitError.invalidContent("fold-in prior \(priorVagueID) is not a vague item")
        }
        guard prior.lineageID == vagueV2.lineageID else {
            throw LocusKitError.invalidContent(
                "fold-in v2 must share the prior vague item's lineage (§3.3 containment)")
        }

        // ── Pre-transaction reads (actor-isolated values resolved here) ──
        // The prior's row above (the vague/lineage preconditions) and the
        // constituents' parent nodes and node names below. The vault-class
        // floor's inputs, the prior's and the constituents' operational
        // bitmaps and actors, are read inside the transaction
        // (`operationalBitmapsAndActors`), never taken from these reads.
        var constituentParentNodeIds: [String] = []
        for cid in enlargedConstituentIDs {
            let row = try await LocusID.preferredRow(table: "drawers", id: cid,
                rows: storage.rowStore, columns: ["parent_node_id"])
            guard let row else {
                throw LocusKitError.drawerNotFound(id: cid)
            }
            constituentParentNodeIds.append(Self.string(row["parent_node_id"]))
        }
        let allParents = [vagueV2.parentNodeId] + constituentParentNodeIds
        let nodeNames = try await resolveNodeNames(parentNodeIds: allParents)
        let v2Names = nodeNames[vagueV2.parentNodeId] ?? (wing: "", room: "")

        // One _consolidated_from tunnel per constituent. Each tier is stamped
        // inside the transaction by `stampedTunnel`, once v2 is held: the highest
        // of its two endpoints' tiers (sensitivity inheritance, §D.1). Supersedes
        // tunnels resolve both endpoints from that transaction's own rows.
        let consolidatedTunnels: [Tunnel] = zip(enlargedConstituentIDs, constituentParentNodeIds)
            .map { (cid, pNodeId) in
                let cNames = nodeNames[pNodeId] ?? (wing: "", room: "")
                return Tunnel(
                    id: "_consolidated_from:\(vagueV2.id):\(cid)",
                    sourceWing: v2Names.wing, sourceRoom: v2Names.room,
                    sourceDrawerId: vagueV2.id,
                    targetWing: cNames.wing, targetRoom: cNames.room,
                    targetDrawerId: cid,
                    label: "_consolidated_from",
                    kind: .references,
                    addedBy: addedBy,
                    filedAt: now
                )
            }
        let captureBody = try gatedCaptureBody(vagueV2, now: now)
        let v2Operational = vagueV2.operationalBitmap

        try await sourceTransaction(isolation: .serializable, now: now) { txn in
            let siblingIDs = try await self.lineageSiblingsForSupersession(
                lineageID: vagueV2.lineageID, excludingID: vagueV2.id, priorID: priorVagueID,
                rows: txn.rowStore)
            // The constituents' bitmaps and actors as this transaction sees
            // them, so a bit a peer set before it opened (bit 31, bit 30) is
            // written back (LOCUSKIT_SPEC § operationalBitmap bit 31:
            // everAccepted), and the prior's, so a bit 30
            // raised on it after the pre-transaction read is not missed.
            let constituentMarks = try await Self.operationalBitmapsAndActors(enlargedConstituentIDs,
                                                                              rows: txn.rowStore)
            let priorMark = try await Self.operationalBitmapsAndActors([priorVagueID], rows: txn.rowStore)
            // Privacy marks inherit (LOCUSKIT_SPEC § operationalBitmap bit 30,
            // derived drawers): the fold-in must carry bit 30 when the prior
            // vague item or any constituent, as read in this transaction, is
            // vault-sourced (bit 30 or the vault-import rule). A refusal rolls
            // the transaction back.
            try Self.requireInheritedVaultClass(v2Operational, inputs: constituentMarks + priorMark)
            try await captureBody(txn)
            for tunnel in consolidatedTunnels {
                let stamped = try await Self.stampedTunnel(tunnel, rows: txn.rowStore)
                _ = try await txn.rowStore.insert(table: "tunnels", values: Self.tunnelValues(stamped))
            }
            try await Self.markRepresentedByVague(enlargedConstituentIDs, current: constituentMarks.map(\.0),
                                                  rows: txn.rowStore)
            for priorID in [priorVagueID] + siblingIDs {
                try await self.supersedePredecessor(vagueV2, priorID: priorID, addedBy: addedBy,
                    reason: "fold-in reconsolidation, vague lineage \(vagueV2.lineageID.uuidString)",
                    now: now, txn: txn)
            }
        }
        emitDrawerCapture(start: startTs, end: Date().timeIntervalSince1970,
                          ts: now.timeIntervalSince1970, estateTag: estateUuid.uuidString)
    }
}
