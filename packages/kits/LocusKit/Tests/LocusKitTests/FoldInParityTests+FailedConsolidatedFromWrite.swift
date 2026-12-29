// FoldInParityTests+FailedConsolidatedFromWrite.swift
// FoldInParityTests: a failed consolidated-from write rolls the whole consolidation back.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension FoldInParityTests {
    // MARK: A failed consolidated-from write rolls the whole consolidation back

    /// True when `error` is PersistenceKit's duplicate-key refusal. Both backends
    /// raise it on a repeated primary key.
    private func isDuplicateKey(_ error: any Error) -> Bool {
        guard let storageError = error as? StorageError else { return false }
        if case .duplicateKey = storageError { return true }
        return false
    }

    @Test("consolidateTransactionally rolls back when a consolidated-from write fails", arguments: ["InMemory", "SQLite"])
    func consolidationFailedConsolidatedFromWriteRollsBack(_ backend: String) async throws {
        let base = storage(backend)
        let estate = try await Estate.create(storage: base, owner: owner, now: now)
        let constituents = try await captureConstituents(estate)
        let vague = makeVague(parentNodeId: constituents[0].parentNodeId)
        // Fail the last consolidated-from insert, after the vague capture and the earlier tunnel writes.
        let sentinelID = "_consolidated_from:\(vague.id):\(constituents[2].id)"
        try await estate.addTunnel(Tunnel(id: sentinelID,
            sourceWing: "fold-in-wing", sourceRoom: "fold-in-room", sourceDrawerId: vague.id,
            targetWing: "fold-in-wing", targetRoom: "fold-in-room", targetDrawerId: constituents[2].id,
            label: "_consolidated_from", kind: .references, addedBy: "fold-in-actor", filedAt: now))
        let drawers = try await estate.allDrawers().sorted { $0.id < $1.id }
        let tunnels = try await estate.allTunnels().sorted { $0.id < $1.id }
        do {
            try await estate.consolidateTransactionally(vagueDrawer: vague,
                                                        constituentIDs: constituents.map(\.id),
                                                        addedBy: "fold-in-actor", now: now)
            Issue.record("\(backend): consolidation must throw on the duplicate consolidated-from tunnel")
        } catch {
            #expect(isDuplicateKey(error), "\(backend): expected a duplicate-key refusal, got \(error)")
        }
        #expect(try await estate._peekDrawer(id: vague.id) == nil, "\(backend): the vague drawer must roll back")
        let vagueTunnels = try await estate.allTunnels().filter { $0.id.hasPrefix("_consolidated_from:\(vague.id):") }
        #expect(vagueTunnels.map(\.id) == [sentinelID],
                "\(backend): only the sentinel may carry the vague drawer's consolidated-from ids")
        for constituent in constituents {
            let stored = try await estate._peekDrawer(id: constituent.id)
            #expect(stored?.operationalBitmap == constituent.operationalBitmap,
                    "\(backend): constituent bitmap must not change")
            #expect(((stored?.operationalBitmap ?? 0) & DrawerFeatureFlags.representedByVague.rawValue) == 0,
                    "\(backend): no constituent may carry bit 21 (represented-by-vague)")
        }
        #expect(try await estate.allDrawers().sorted { $0.id < $1.id } == drawers,
                "\(backend): drawer snapshot must not change")
        #expect(try await estate.allTunnels().sorted { $0.id < $1.id } == tunnels,
                "\(backend): tunnel snapshot must not change")
    }
}
