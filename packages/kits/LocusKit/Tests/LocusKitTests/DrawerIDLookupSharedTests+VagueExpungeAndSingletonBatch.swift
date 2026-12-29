// DrawerIDLookupSharedTests+VagueExpungeAndSingletonBatch.swift

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension DrawerIDLookupSharedTests {

    // MARK: - 18. Vague expunge across constituent spellings

    /// Expunging a vague drawer clears `representedByVague` on every physical copy of a constituent,
    /// not only on the copy the single `_consolidated_from` edge names.
    @Test("vague_expunge_clears_all_constituent_spellings", arguments: backends)
    func vague_expunge_clears_all_constituent_spellings(_ backend: String) async throws {
        let representedBits = DrawerFeatureFlags.representedByVague.rawValue
        for edgeTarget in [vectorUpper, vectorLower] {
            let h = try await lookupHarness(backend)
            let vague = TestStorage.tid("vague-summary")
            try await plantLookupDrawer(h, id: vague, content: "vague summary",
                                        operational: DrawerFeatureFlags.isVague.rawValue)
            try await plantLookupDrawer(h, id: vectorUpper, content: "constituent", operational: representedBits)
            try await plantLookupDrawer(h, id: vectorLower, content: "constituent", operational: representedBits)
            _ = try await h.store.addTunnel(lookupTunnel(TestStorage.tid("consolidated-edge"),
                                                         source: vague, target: edgeTarget,
                                                         label: "_consolidated_from"))
            _ = try await h.store.expungeGated(drawerId: vague, changedBy: "test",
                                               now: lookupEpoch.addingTimeInterval(300))
            let copies = try await lookupRows(h.base, "drawers", "id", [vectorUpper, vectorLower])
            #expect(copies.count == 2, "\(backend) edge \(edgeTarget): both constituent copies are stored")
            for copy in copies {
                #expect(lookupBits(copy["operationalBitmap"]) & representedBits == 0,
                        "\(backend) edge \(edgeTarget): every constituent copy loses representedByVague")
            }
        }
    }

    // MARK: - 19. Singleton batch selection

    /// A one-id batch read through the estate returns the caller's exact copy first, whatever the order
    /// the copies were stored in.
    @Test("singleton_batch_prefers_exact_physical_copy", arguments: backends)
    func singleton_batch_prefers_exact_physical_copy(_ backend: String) async throws {
        for requested in [vectorUpper, vectorLower] {
            let other = requested == vectorUpper ? vectorLower : vectorUpper
            for exactFirst in [true, false] {
                let (estate, h) = try await lookupEstateFixture(backend)
                let exactContent = "exact copy \(requested)"
                let otherContent = "other copy \(other)"
                if exactFirst {
                    try await plantLookupDrawer(h, id: requested, content: exactContent)
                    try await plantLookupDrawer(h, id: other, content: otherContent)
                } else {
                    try await plantLookupDrawer(h, id: other, content: otherContent)
                    try await plantLookupDrawer(h, id: requested, content: exactContent)
                }
                let found = try await estate.getDrawers(ids: [requested])
                #expect(found.first?.id == requested,
                        "\(backend) requested \(requested), exactFirst \(exactFirst): the exact copy leads the batch")
                #expect(found.first?.content == exactContent,
                        "\(backend) requested \(requested), exactFirst \(exactFirst): its content is the exact copy's")
            }
        }
    }
}
