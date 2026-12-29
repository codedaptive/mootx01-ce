// RecallTombstoneFilterTests+ScanAndGraphCuts.swift
// RecallTombstoneFilterTests: the browse head cut and the graph-neighbour cap (suite declared in RecallTombstoneFilterTests.swift).

import Testing
import Foundation
import CorpusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitTestSupport
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import SubstrateML
@testable import SynapseKit
@testable import GeniusLocusKit

extension RecallTombstoneFilterTests {
    // MARK: - Browse head cut (scan lane)

    /// A browse with no question cuts the frame scan's head at `frontierK` after
    /// CorpusKit's tombstones leave the scan. Sixty-five drawers, `frontierK` at its
    /// floor of 64, and the newest drawer tombstoned: the browse returns the 64 live
    /// drawers. Were the filter bypassed, the tombstoned newest would sit in the head
    /// and the cut would drop the oldest live drawer instead.
    @Test func browseHeadCutSkipsTombstonedDrawer() async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        var ids: [String] = []
        for index in 0...64 {
            let drawer = try await kit.capture(
                handle, timedFrame("browse head drawer \(index)", eventTime: now.addingTimeInterval(Double(index))), now: now.addingTimeInterval(TimeInterval(index)))
            ids.append(drawer.id)
        }
        let newest = try #require(ids.last)
        try await tombstone(newest, storage: storage)
        await kit.bumpRecallGeneration(handle)

        let result = try await kit.recall(handle, recallRequest(frontierK: 64, limit: 100), now: now.addingTimeInterval(3_600))
        #expect(!result.hits.contains { $0.id == newest },
                "the tombstoned newest drawer is not in the browse head")
        #expect(Set(result.hits.map(\.id)) == Set(ids.dropLast()),
                "the browse returns exactly the 64 live drawers (got \(result.hits.count))")
    }

    // MARK: - Graph-neighbour cap (graph lane)

    /// The graph lane reads CorpusKit's tombstones before the per-source cap of 32.
    /// The anchor has 33 tunnels: the tombstoned target is filed first, so without the
    /// filter it takes one of the 32 slots and the last live target is cut. The query
    /// word appears only in the anchor, so the live targets reach the result through
    /// the graph lane alone.
    @Test func graphNeighbourCapSkipsTombstonedTarget() async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        // `.impatient` encodes inline, so the anchor is in the BM25 index the
        // query reads. A `.regular` capture waits for the Corpus drain worker.
        let anchor = try await kit.capture(handle, frame("zyzzyva anchor drawer"), mode: .impatient, now: now)
        let victim = try await kit.capture(handle, frame("graph cap victim drawer"), mode: .impatient, now: now)
        let store = try await kit.ensureKGStore(for: handle, now: now)
        func link(_ target: String, label: String, filedAt: Date) async throws {
            _ = try await store.addTunnel(Tunnel(
                id: "cap-\(label)", sourceWing: "tombstone-filter", sourceRoom: "tombstone-filter",
                sourceDrawerId: anchor.id, targetWing: "tombstone-filter", targetRoom: "tombstone-filter",
                targetDrawerId: target, label: label, addedBy: "tombstone-filter-tests", filedAt: filedAt))
        }
        try await link(victim.id, label: "victim", filedAt: now)
        var lastLive = ""
        for k in 1...32 {
            let target = try await kit.capture(handle, frame("graph cap live drawer \(k)"), mode: .impatient, now: now)
            try await link(target.id, label: "live-\(k)", filedAt: now.addingTimeInterval(Double(k)))
            lastLive = target.id
        }
        try await tombstone(victim.id, storage: storage)
        await kit.bumpRecallGeneration(handle)

        let result = try await kit.recall(handle, recallRequest(query: "zyzzyva"), now: now.addingTimeInterval(3_600))
        #expect(!result.hits.contains { $0.id == victim.id },
                "the tombstoned target is not recalled as a graph neighbour")
        let last = result.hits.first { $0.id == lastLive }
        #expect(last?.sources.contains(.locusGraph) == true,
                "the last live target is recalled through the graph lane (sources \(last?.sources ?? []))")
    }
}
