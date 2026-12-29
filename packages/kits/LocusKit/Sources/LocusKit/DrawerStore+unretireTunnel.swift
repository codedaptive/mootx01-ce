// DrawerStore+unretireTunnel.swift
//
// `unretireTunnel`: Clear bit 13 of `operationalBitmap` to un-retire a tunnel.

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
    /// Clear bit 13 of `operationalBitmap` to un-retire a tunnel.
    ///
    /// Reverses a prior `retireTunnel` call without auditing. Only bit 13
    /// changes; lifecycle and tombstone are untouched, so clearing retirement
    /// alone does not guarantee inclusion in `allActiveTunnels`.
    ///
    /// Throws `tunnelNotFound` if no tunnel with `tunnelId` exists; this raw
    /// method does not exclude tombstoned rows.
    public func unretireTunnel(id tunnelId: String, changedBy: String, now: Date) async throws {
        guard let existing = try await getTunnel(id: tunnelId) else {
            throw LocusKitError.tunnelNotFound(id: tunnelId)
        }
        let active = existing.withUnretired()
        _ = try await storage.rowStore.update(
            table: "tunnels",
            values: ["operationalBitmap": .bitmap(active.operationalBitmap)],
            where: .eq(Column(table: "tunnels", name: "id"), .text(tunnelId))
        )
    }
}
