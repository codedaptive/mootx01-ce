// RecallTombstoneFilterTests+ContainerCentroids.swift
// RecallTombstoneFilterTests: container centroids and the Arctic span read (suite declared in RecallTombstoneFilterTests.swift).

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

/// A fixed two-dimensional span encoder. Every query and every span maps to the
/// unit vector, so Arctic and container scores tie and only a tombstone changes
/// which sources come back.
private struct TombstoneSpanEncoder: SpanEncoder {
    let spec = EncoderModelSpec(
        modelID: "tombstone-arctic-w60", modelVersion: "1.0", dim: 2,
        queryPrefix: "", docPrefix: "", pooling: .mean, tokenizerHash: "tombstone-filter-fixed",
        windowWords: 60, overlapDivisor: 2, maxSpans: 8, maxSequence: 512)
    func encodeQuery(_ text: String) async throws -> [Float] { [1, 0] }
    func encodeSpans(_ spans: [String]) async throws -> [[Float]] { spans.map { _ in [1, 0] } }
}

extension RecallTombstoneFilterTests {
    // MARK: - Container centroids and the Arctic span read

    /// One room of four sources, each with two stored spans under a fixed
    /// two-dimensional encoder that is the estate's serving model. Four sources
    /// keep the room at or above the three-source publication floor after one
    /// of them is tombstoned.
    private struct ContainerFixture {
        let kit: GeniusLocusKit
        let handle: EstateHandle
        let storage: any Storage
        /// The room's node id, lowercased, as container items report it.
        let room: String
        let sources: [String]
    }

    private func provisionContainerEstate() async throws -> ContainerFixture {
        let (kit, handle, storage) = try await provisionGLKEstate()
        let vectors = try #require(await kit.registeredVectorStore(for: handle))
        // Registered before any capture, so the serving model is in place when
        // the spans are written.
        let encoder = TombstoneSpanEncoder()
        await kit.registerSpanEncoder(encoder, for: handle)
        await kit.registerSpanRerank(SpanEncoderQuerySeam(encoder: encoder),
                                     spanVectors: SynapseSpanVectorReader(store: vectors),
                                     head: 30, for: handle)
        var sources: [String] = []
        var room = ""
        for body in containerBodies {
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: body, channel: .typed, room: "tombstone-room",
                latticeAnchor: .udc("000"), addedBy: "tombstone-filter-tests",
                embeddingModelID: "test-model-v1", wing: "tombstone-wing"), now: now.addingTimeInterval(TimeInterval(sources.count)))
            // The span's content version is the drawer's current content version,
            // so the container fold and the Arctic read both admit the row.
            let spans = [0, 1].map { index in
                SpanVectorInput(index: UInt32(index), int8: [100, 0], scale: 0.01,
                                startWord: 60 * index, endWord: 60 * (index + 1),
                                contentVersion: SpanContentVersion.fnv1a64(body))
            }
            try await vectors.writeSpanVectors(
                itemID: drawer.id, modelID: encoder.spec.modelID, modelVersion: "1.0",
                spans: spans, filedAt: now)
            room = drawer.parentNodeId.lowercased()
            sources.append(drawer.id)
        }
        return ContainerFixture(kit: kit, handle: handle, storage: storage,
                                room: room, sources: sources)
    }

    /// A container's representative sources never include a CorpusKit-tombstoned
    /// drawer. The victim is the smallest source id, so the representative cut
    /// (the first three ids in order) takes it while it is live.
    @Test func containerRepresentativesSkipTombstonedDrawer() async throws {
        let env = try await provisionContainerEstate()
        defer { Task { try? await env.kit.close(env.handle) } }
        _ = try await env.kit.rebuildContainerCentroids(env.handle, now: now)
        let victim = try #require(env.sources.min())
        func namesVictim(_ read: SignalReadResult) -> Bool {
            read.items.contains { item in
                item.container?.representativeSources.contains { $0.id == victim } == true
            }
        }

        let before = try await env.kit.queryContainerSignal(env.handle, query: "lease watcher", limit: 16)
        #expect(namesVictim(before), "precondition: the victim is a representative while live")

        try await tombstone(victim, storage: env.storage)
        await env.kit.bumpRecallGeneration(env.handle)
        let published = try await env.kit.queryContainerSignal(env.handle, query: "lease watcher", limit: 16)
        #expect(!namesVictim(published),
                "no container returned from the published checkpoint names the tombstoned drawer")

        _ = try await env.kit.rebuildContainerCentroids(env.handle, now: now.addingTimeInterval(1))
        let rebuilt = try await env.kit.queryContainerSignal(env.handle, query: "lease watcher", limit: 16)
        #expect(!rebuilt.items.isEmpty, "the room keeps three live sources and is still suggested")
        #expect(!namesVictim(rebuilt), "no container returned after a rebuild names the tombstoned drawer")
    }

    /// The Arctic span read returns no span of a CorpusKit-tombstoned drawer, and
    /// still returns the live sources.
    @Test func arcticSpanReadSkipsTombstonedDrawer() async throws {
        let env = try await provisionContainerEstate()
        defer { Task { try? await env.kit.close(env.handle) } }
        let victim = try #require(env.sources.min())
        let live = Set(env.sources).subtracting([victim])

        let before = try await env.kit.queryArcticSignal(env.handle, query: "lease watcher", limit: 16)
        #expect(before.items.contains { $0.id == victim },
                "precondition: the victim's stored spans are read while live")

        try await tombstone(victim, storage: env.storage)
        await env.kit.bumpRecallGeneration(env.handle)
        let after = try await env.kit.queryArcticSignal(env.handle, query: "lease watcher", limit: 16)
        #expect(!after.items.contains { $0.id == victim },
                "no Arctic item is the tombstoned drawer")
        #expect(after.items.contains { live.contains($0.id) },
                "a live drawer is still returned by the Arctic read")
    }

    /// The container's cohort centroid folds only live sources. Observable
    /// through `queryContainerSignal`: after a tombstone and a rebuild the room's
    /// evidence counts three sources and six spans, not four and eight.
    @Test func containerCentroidFoldExcludesTombstonedSource() async throws {
        let env = try await provisionContainerEstate()
        defer { Task { try? await env.kit.close(env.handle) } }
        _ = try await env.kit.rebuildContainerCentroids(env.handle, now: now)
        func roomEvidence(_ read: SignalReadResult) -> SignalContainerEvidence? {
            read.items.first { $0.id == env.room }?.container
        }

        let before = try await env.kit.queryContainerSignal(env.handle, query: "lease watcher", limit: 16)
        let published = try #require(roomEvidence(before))
        #expect(published.distinctSourceCount == 4 && published.spanCount == 8,
                "precondition: four live sources, two spans each")

        let victim = try #require(env.sources.min())
        try await tombstone(victim, storage: env.storage)
        _ = try await env.kit.rebuildContainerCentroids(env.handle, now: now.addingTimeInterval(1))
        let after = try await env.kit.queryContainerSignal(env.handle, query: "lease watcher", limit: 16)
        let rebuilt = try #require(roomEvidence(after))
        #expect(rebuilt.distinctSourceCount == 3,
                "the cohort drops the tombstoned source from its distinct-source count")
        #expect(rebuilt.spanCount == 6,
                "the cohort drops the tombstoned source's two spans from its span count")
    }
}
