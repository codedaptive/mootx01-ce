// DrawerStore+consolidateTransactionally.swift
//
// `consolidateTransactionally`: the vague tier's consolidation write.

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
    /// Atomically consolidate N constituents into a pre-built vague drawer.
    ///
    /// Executes steps 2–4 of the spec §3.2 in one serializable transaction:
    ///   2. Capture the vague drawer (via `gatedCaptureBody`).
    ///   3. Create `_consolidated_from` tunnels (vague → each constituent).
    ///   4. Set `representedByVague` (bit 21) on each constituent.
    ///
    /// Before constituent reads or any write, the transaction refuses a lineage
    /// containing a living drawer (declared states 0–3). Historical-only lineages
    /// capture with no predecessor; only fold-in supersedes (R-258).
    ///
    /// The caller (ConsolidationSweep) is responsible for:
    ///   - Constructing `vagueDrawer` with `isVague` (bit 20) set and
    ///     a fresh `lineageID` (D13).
    ///   - Combining and distilling constituent content (step 1 of §3.2).
    ///   - Setting `vagueLevel` (bits 22–23) on `vagueDrawer` (D14).
    ///   - Enforcing D5 (min 3 constituents) and D7 (>20 fallback).
    ///   - Setting the vault-class bit 30 on `vagueDrawer` when any
    ///     constituent is vault-sourced (bit 30 or the vault-import rule,
    ///     `VaultImportRule.isVaultSourced`); this method refuses (`invalidContent`) a
    ///     vague drawer that lacks it (LOCUSKIT_SPEC § operationalBitmap bit 30,
    ///     derived drawers).
    ///
    /// PersistenceKit v1.0 constraint: no nested transactions.
    /// `gatedCaptureBody` returns a `@Sendable` closure that is executed
    /// inside this method's one `sourceTransaction(isolation: .serializable, now:)`,
    /// so the vague capture and the N side-effect writes land in ONE commit.
    public func consolidateTransactionally(
        vagueDrawer: Drawer,
        constituentIDs: [String],
        addedBy: String,
        now: Date
    ) async throws {
        let startTs = Date().timeIntervalSince1970
        // Thrown, not a precondition: a background consolidation job passing a
        // malformed drawer must surface an error the caller can handle, never
        // crash the daemon process.
        guard (vagueDrawer.operationalBitmap & DrawerFeatureFlags.isVague.rawValue) != 0 else {
            throw LocusKitError.invalidContent(
                "vagueDrawer must have isVague (bit 20) set before consolidateTransactionally")
        }
        guard constituentIDs.count >= 3 else {
            throw LocusKitError.invalidContent(
                "consolidation requires at least 3 constituents (D5); got \(constituentIDs.count)")
        }

        // ── Pre-transaction: resolve all actor-isolated values ───────────────
        // Constituent parent nodes are read here only for cosmetic tunnel names.
        // A missing constituent gets an empty parent id; its existence is checked
        // inside the transaction, after the living-lineage refusal. HLC/vocabulary
        // state is captured here for the @Sendable closure; constituent bitmaps
        // and actors are read inside it (`operationalBitmapsAndActors`).

        var constituentParentNodeIds: [String] = []
        for cid in constituentIDs {
            let row = try await LocusID.preferredRow(table: "drawers", id: cid,
                rows: storage.rowStore, columns: ["parent_node_id"])
            constituentParentNodeIds.append(row.map { Self.string($0["parent_node_id"]) } ?? "")
        }

        let allParentNodeIds = [vagueDrawer.parentNodeId] + constituentParentNodeIds
        let nodeNames = try await resolveNodeNames(parentNodeIds: allParentNodeIds)
        let vagueNames = nodeNames[vagueDrawer.parentNodeId] ?? (wing: "", room: "")

        // One _consolidated_from tunnel per constituent. Its tier is stamped
        // inside the transaction by `stampedTunnel`, once the vague drawer is
        // held: the highest of the vague item's and the constituent's tiers
        // (sensitivity inheritance, §D.1).
        let consolidatedTunnels: [Tunnel] = zip(constituentIDs, constituentParentNodeIds)
            .map { (cid, pNodeId) in
                let cNames = nodeNames[pNodeId] ?? (wing: "", room: "")
                return Tunnel(
                    id: "_consolidated_from:\(vagueDrawer.id):\(cid)",
                    sourceWing: vagueNames.wing, sourceRoom: vagueNames.room,
                    sourceDrawerId: vagueDrawer.id,
                    targetWing: cNames.wing, targetRoom: cNames.room,
                    targetDrawerId: cid,
                    label: "_consolidated_from",
                    kind: .references,
                    addedBy: addedBy,
                    filedAt: now
                )
            }

        // Get the capture closure (reads actor-isolated HLC/vocabulary).
        let captureBody = try gatedCaptureBody(vagueDrawer, now: now)
        let vagueOperational = vagueDrawer.operationalBitmap

        // ── Atomic transaction: lineage check, then steps 2–4 ─────────────────
        try await sourceTransaction(isolation: .serializable, now: now) { txn in
            try await Self.requireNoLivingDrawerInLineage(vagueDrawer.lineageID, rows: txn.rowStore)

            // The constituents' bitmaps and actors as this transaction sees
            // them, so a bit a peer set before it opened (bit 31, bit 30) is
            // written back (LOCUSKIT_SPEC § operationalBitmap bit 31:
            // everAccepted) and the floor below judges the
            // marks this commit is built on.
            let constituentMarks = try await Self.operationalBitmapsAndActors(constituentIDs,
                                                                              rows: txn.rowStore)
            // Privacy marks inherit (LOCUSKIT_SPEC § operationalBitmap bit 30,
            // derived drawers): a vague drawer built from a vault-sourced
            // constituent (bit 30 or the vault-import rule) must carry bit 30.
            // The builder sets it; this is the floor for any builder that does
            // not. A refusal rolls the transaction back.
            try Self.requireInheritedVaultClass(vagueOperational, inputs: constituentMarks)

            // Step 2: Capture the vague drawer.
            try await captureBody(txn)

            // Step 3: Write _consolidated_from tunnels to every constituent.
            for tunnel in consolidatedTunnels {
                let stamped = try await Self.stampedTunnel(tunnel, rows: txn.rowStore)
                _ = try await txn.rowStore.insert(table: "tunnels", values: Self.tunnelValues(stamped))
            }

            // Step 4: Set representedByVague (bit 21) on every constituent.
            try await Self.markRepresentedByVague(constituentIDs, current: constituentMarks.map(\.0),
                                                  rows: txn.rowStore)
        }
        emitDrawerCapture(start: startTs, end: Date().timeIntervalSince1970,
                          ts: now.timeIntervalSince1970, estateTag: estateUuid.uuidString)
    }
}
