// DrawerStore+RetireTunnel.swift
//
// `retireTunnel`: tunnel retirement.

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
    /// Flip bit 13 of `operationalBitmap` to retire a tunnel.
    ///
    /// Retrieves the current tunnel, sets the retirement bit, and persists
    /// the updated bitmap. Throws `notFound` if no non-tombstoned tunnel with
    /// `tunnelId` exists.
    ///
    /// Audit: the caller (NeuronKit via the GLK seam) is responsible for
    /// writing a diary entry that records the retirement decision and its
    /// OMEGA cycle context. This method performs only the bitmap update.
    ///
    /// Reversible: call `unretireTunnel(id:changedBy:now:)` to clear bit 13
    /// and bring the tunnel back into active reads.
    ///
    /// - Parameters:
    ///   - tunnelId:  id of the tunnel to retire.
    ///   - changedBy: agent name performing the retirement (for future audit fields).
    ///   - now:       deterministic clock supplied by the caller.
    /// - Throws: `LocusKitError.notFound` if the tunnel does not exist.
    public func retireTunnel(id tunnelId: String, changedBy: String, now: Date) async throws {
        guard let existing = try await getTunnel(id: tunnelId) else {
            throw LocusKitError.tunnelNotFound(id: tunnelId)
        }
        let retired = existing.withRetired()
        _ = try await storage.rowStore.update(
            table: "tunnels",
            values: ["operationalBitmap": .bitmap(retired.operationalBitmap)],
            where: .eq(Column(table: "tunnels", name: "id"), .text(tunnelId))
        )
    }
}
