// DrawerStore+stampTunnelReview.swift
//
// `stampTunnelReview`: Persist a review-ladder state change: `operationalBitmap` (the
// endorsed/contested/lifecycle bits) and the `ext` review ledger, in one update.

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
    /// Persist a review-ladder state change: `operationalBitmap` (the
    /// endorsed/contested/lifecycle bits) and the `ext` review ledger,
    /// in one update.
    ///
    /// This is the write primitive behind the GLK endorsement verbs
    /// (`endorseTunnel` / `objectToTunnel`) — LocusKit owns the column,
    /// GLK owns the review policy. The caller supplies the fully-formed
    /// bitmap and canonical ledger serialization; no interpretation
    /// happens here.
    ///
    /// Conditional write: if the tunnel is no longer `.proposed` at write
    /// time (because a concurrent `respondToTunnel` accepted or withdrew it),
    /// the write is rejected with `tunnelNoLongerProposed` so the caller can
    /// treat the stale model vote as a no-op. The user's lifecycle decision
    /// is always authoritative.
    ///
    /// - Throws: `tunnelNotFound` if no tunnel with `tunnelId` exists;
    ///           `tunnelNoLongerProposed` if the tunnel has left the
    ///           `.proposed` lifecycle since the caller's last read.
    public func stampTunnelReview(
        id tunnelId: String,
        operationalBitmap: Int64,
        ext: String?
    ) async throws {
        guard let existing = try await getTunnel(id: tunnelId) else {
            throw LocusKitError.tunnelNotFound(id: tunnelId)
        }
        // Conditional write: only apply when the tunnel is still proposed.
        // A concurrent respondToTunnel (accept or withdraw) moves the lifecycle
        // — the stale bitmap from the model reviewer must not clobber that decision.
        guard existing.lifecycle == .proposed else {
            throw LocusKitError.tunnelNoLongerProposed(id: tunnelId)
        }
        _ = try await storage.rowStore.update(
            table: "tunnels",
            values: [
                "operationalBitmap": .bitmap(operationalBitmap),
                "ext": ext.map { TypedValue.json(Data($0.utf8)) } ?? .null
            ],
            where: .eq(Column(table: "tunnels", name: "id"), .text(tunnelId))
        )
    }
}
