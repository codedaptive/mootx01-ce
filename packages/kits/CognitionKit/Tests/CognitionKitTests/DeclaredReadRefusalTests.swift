// DeclaredReadRefusalTests.swift
// Over 150 lines: one suite and its estate seeding; the fault types are in
// WalkHydrationFault*.swift.
//
// PersistenceKit refuses an undeclared read with a thrown error (S-197). A
// recipe that turns a thrown GLK read into a default hides that refusal. These
// tests pin ConnectedRecall's walk-only hydration (`kit.hydrate`): a failed
// hydration must propagate, and a caller filter that excludes a walk-only
// drawer must drop the row rather than emit it empty. The Rust twins carry the
// snake_case of the same names.
//
// Topology, the same as RecallRoomDisplayNameTests' walk-only tests:
//
//   ledger (anchor A, indexed) --tunnel--> hall (bridge B, NOT indexed)
//                                          --tunnel--> archive (target T, NOT indexed)
//
// A is the only recall hit. The walk from A reaches T, which makes T a
// walk-only row that ConnectedRecall must hydrate.

import Testing
import Foundation
import GeniusLocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import LocusKit
@testable import SynapseKit
@testable import CognitionKit
import CognitionKitTestSupport

// MARK: - Tests

@Suite("DeclaredReadRefusal")
struct DeclaredReadRefusalTests {

    /// Every drawer and tunnel sits in this wing; `ConnectedRecall.run(wing:)`
    /// reads its tunnels.
    private static let wing = "ops"

    /// Fixed reference time, so ranking is reproducible.
    private static let seedTime = Date(timeIntervalSinceReferenceDate: 1_000_000)

    private static let query = "quarterly reconciliation ledger"
    private static let anchorContent = "The quarterly reconciliation ledger closed at 4217 pounds."
    private static let bridgeContent = "Cross-reference note for the batch."
    private static let targetContent = "Retired batch notes kept for reference."

    private struct Fixture {
        let kit: GeniusLocusKit
        let handle: EstateHandle
        let corpus: CorpusContentEngine
        let vectors: VectorStore
        let anchor: Drawer
        let bridge: Drawer
        let target: Drawer
    }

    /// Opens an in-memory estate through `wrap(storage)`, seeds the walk-only
    /// topology, and registers the lanes. `wrap` returns the storage GLK opens;
    /// the estate is created on the bare storage first.
    private func seedWalkOnly(
        wrap: (InMemoryStorage) -> any Storage
    ) async throws -> Fixture {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "declared-read-refusal")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let estate = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.seedTime)
        let handle = try await kit.open(storage: wrap(storage), owner: owner, now: Self.seedTime)
        // The corpus and its source estate sit on the bare storage, so the
        // fault counts only GLK's reads through the wrapper.
        let corpus = try await CorpusContentEngine(
            storage: storage,
            configuration: CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent),
            source: LocusDrawerCorpusContentSource(estate: estate), models: [.default])
        let vsStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vsStorage.migrate(to: VectorStore.schemaDeclaration)
        let vectors = VectorStore(storage: vsStorage)

        func capture(room: String, _ content: String) async throws -> Drawer {
            try await kit.capture(handle, CaptureFrame(
                content: content, channel: .typed, room: room, latticeAnchor: .udc("000"),
                addedBy: "tester", embeddingModelID: "test-model-v1", wing: Self.wing), now: Self.seedTime)
        }
        func link(_ source: Drawer, _ sourceRoom: String,
                  _ target: Drawer, _ targetRoom: String) async throws {
            _ = try await kit.captureTunnel(handle, TunnelCaptureFrame(
                sourceWing: Self.wing, sourceRoom: sourceRoom,
                targetWing: Self.wing, targetRoom: targetRoom,
                label: "relates", addedBy: "tester",
                sourceDrawerId: source.id, targetDrawerId: target.id, kind: .references), now: Self.seedTime)
        }

        let anchor = try await capture(room: "ledger", Self.anchorContent)
        let bridge = try await capture(room: "hall", Self.bridgeContent)
        let target = try await capture(room: "archive", Self.targetContent)
        // Only the anchor is indexed, so only it is a recall hit; the target is
        // reachable only through the walk.
        try await corpus.indexContent(id: anchor.id, now: Self.seedTime)
        let engram = try await corpus.embed(anchor.content)
        let modelID = await corpus.modelID
        try await vectors.addVector(
            itemID: anchor.id, engram: engram,
            modelID: modelID, modelVersion: "1.0", filedAt: Self.seedTime)
        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerVectorStore(vectors, for: handle)
        try await link(anchor, "ledger", bridge, "hall")
        try await link(bridge, "hall", target, "archive")
        return Fixture(kit: kit, handle: handle, corpus: corpus, vectors: vectors,
                       anchor: anchor, bridge: bridge, target: target)
    }

    // slow: end-to-end product validation (live estate, FDC build)
    @Test("ConnectedRecall propagates a failed walk-only hydration")
    func connectedRecallSurfacesWalkHydrationRefusal() async throws {
        try await withSharedCognitionLock {
            let fault = WalkHydrationFault()
            let f = try await seedWalkOnly { WalkHydrationFaultingStorage(wrapping: $0, fault: fault) }

            await #expect(throws: WalkHydrationFault.error) {
                _ = try await ConnectedRecall.run(
                    kit: f.kit, handle: f.handle, query: Self.query, wing: Self.wing,
                    filter: .unconfirmed, limit: 10, now: Self.seedTime)
            }
            // The fault fired exactly once, at the walk hydration, so a throw
            // (or a missing one) is about that read and no other.
            #expect(fault.fired == 1, "the walk hydration read was faulted (fired \(fault.fired))")
        }
    }

    // slow: end-to-end product validation (live estate, FDC build)
    @Test("ConnectedRecall drops a walk-only row the caller filter excludes")
    func connectedRecallDropsFilterExcludedWalkRow() async throws {
        try await withSharedCognitionLock {
            let f = try await seedWalkOnly { $0 }

            let matches = try await ConnectedRecall.run(
                kit: f.kit, handle: f.handle, query: Self.query, wing: Self.wing,
                filter: .all([.unconfirmed, .idIn([f.anchor.id, f.bridge.id])]), limit: 10, now: Self.seedTime)

            #expect(matches.contains(where: { $0.id == f.anchor.id }),
                    "precondition: the anchor is admitted")
            #expect(!matches.contains(where: { $0.id == f.target.id }),
                    "the filter-excluded walk-only drawer is not emitted")
            #expect(matches.allSatisfy { !$0.content.isEmpty },
                    "every emitted row has content")
        }
    }
}
