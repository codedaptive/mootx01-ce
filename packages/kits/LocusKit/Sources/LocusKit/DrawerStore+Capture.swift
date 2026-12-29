// DrawerStore+Capture.swift
//
// Single-drawer capture: `addDrawer`, `captureDrawer` and the predecessor
// flip with its `supersedes` tunnel.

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
    /// Insert a drawer. Conflicting ids surface as duplicateKey from
    /// the primary-key constraint. Validation runs before any write.
    ///
    /// Per spec section 6.2 / 6.3, when d.lineageID matches a live
    /// (state < 3: active, pending or contested) predecessor, the insert
    /// runs as a supersession cascade: capture the new drawer through the
    /// gate (a genesis event), file a directional supersedes tunnel, then
    /// flip the predecessor to .superseded through the state gate with one
    /// sealed audit event. All source writes share one transaction: active
    /// and contested supersede; pending refuses without writing anything.
    /// Accepted is skipped by implicit selection. Otherwise a plain gated capture.
    ///
    /// Telemetry: emits `locuskit.drawer.capture_latency_ms` and
    /// `locuskit.drawer.capture_count` via IntellectusLib when monitoring
    /// is enabled. Off by default; the emit call short-circuits after
    /// a single Atomic<Bool> load when disabled.
    ///
    /// ## Access: internal — not public (§11.5 Option B add-coverage guarantee)
    ///
    /// Store capture methods are internal; callers outside LocusKit use the
    /// Estate verb surface. `Estate.captureDrawerCovered` commits the source
    /// capture, then applies `containerFP.orIn`; `Estate.addDrawerCovered`
    /// supplies materialized drawers to that same chokepoint. Direct callers
    /// inside the package (e.g. backfill and DrawerStore tests) access this
    /// entry point via `@testable import LocusKit`.
    ///
    /// The clear-side (withdraw / bit-off) is intentionally a no-op everywhere —
    /// stale set bits are a harmless over-approximation (see
    /// ContainerFingerprintStore header). Tightening is done by
    /// `containerFP.rebuildAll` at estate open.
    internal func addDrawer(_ d: Drawer, now: Date) async throws {
        _ = try await captureDrawer(CaptureInput(drawer: d), now: now)
    }

    /// Commit one prepared capture, including named-predecessor inheritance,
    /// through one source transaction. Returns the exact drawer inserted.
    /// `now` stamps observer writes and metric timestamps and seeds fresh audit
    /// ticks; a supersession cascade uses the successor's `filedAt` for its ticks.
    /// Latency uses monotonic uptime so wall-clock changes cannot skew duration.
    internal func captureDrawer(_ input: CaptureInput, now: Date) async throws -> Drawer {
        let startTs = ProcessInfo.processInfo.systemUptime
        let d = input.drawer
        try Self.validateNonEmpty(d.parentNodeId, label: "parentNodeId")
        try Self.validateNonEmpty(d.content, label: "content")
        try Self.validateNonEmpty(d.addedBy, label: "addedBy")
        try Self.validateNonEmpty(d.embeddingModelID, label: "embeddingModelID")
        // I-22 and initial-field legality are enforced by the capture gate's
        // prior==nil branch, not a separate legality validator.
        let stored = try await sourceTransaction(isolation: .serializable, now: now) { txn in
            try await self.captureInTransaction(input, now: now, txn: txn)
        }

        let estateTag = estateUuid.uuidString
        emitDrawerCapture(start: startTs, end: ProcessInfo.processInfo.systemUptime,
                          ts: now.timeIntervalSince1970, estateTag: estateTag)
        return stored
    }

    /// Write one tunnel and gate-validated flip in the open source transaction.
    /// Attribution comes from the capture's drawer or the fold-in call, so every
    /// flip and its tunnel describe the same operation. Errors propagate unchanged
    /// while the caller's transaction rolls back.
    func supersedePredecessor(
        _ d: Drawer, priorID: String, addedBy: String, reason: String, now: Date,
        txn: any StorageTransaction
    ) async throws {
        let tunnel = try await supersedesTunnel(d, priorID: priorID,
            addedBy: addedBy, filedAt: now, rows: txn.rowStore)
        let stamped = try await Self.stampedTunnel(tunnel, rows: txn.rowStore)
        _ = try await txn.rowStore.insert(table: "tunnels", values: Self.tunnelValues(stamped))
        try await mutateStateBody(
            drawerId: priorID, to: .superseded, via: .supersede,
            changedBy: addedBy, reason: reason, now: now, isPredecessorFlip: true
        )(txn)
    }

    /// The `supersedes` tunnel from successor `d` to one flipped row, with
    /// both ends' wing/room names resolved through the transaction's `rows`.
    /// Ordinary cascades supply d's actor/filed time; fold-in supplies the call's.
    private func supersedesTunnel(
        _ d: Drawer, priorID: String, addedBy: String, filedAt: Date, rows: any RowStore
    ) async throws -> Tunnel {
        let priorRow = try await LocusID.preferredRow(table: "drawers", id: priorID, rows: rows)
        guard let priorRow else {
            throw LocusKitError.drawerNotFound(id: priorID)
        }
        let priorParentNodeId = Self.string(priorRow["parent_node_id"])
        let nodeNames = try await resolveNodeNames(
            parentNodeIds: [d.parentNodeId, priorParentNodeId], rows: rows)
        let sourceNames = nodeNames[d.parentNodeId] ?? (wing: "", room: "")
        let priorNames = nodeNames[priorParentNodeId] ?? (wing: "", room: "")
        return Tunnel(
            id: "supersedes:\(d.id):\(priorID)",
            sourceWing: sourceNames.wing, sourceRoom: sourceNames.room, sourceDrawerId: d.id,
            targetWing: priorNames.wing, targetRoom: priorNames.room, targetDrawerId: priorID,
            label: "supersedes", kind: .supersedes,
            addedBy: addedBy, filedAt: filedAt
        )
    }
}
