import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import CorpusKit
@testable import GeniusLocusKit

// DrainCheckpointTests: a fresh estate settles without a full container-centroid rebuild.

extension DrainCheckpointTests {
    /// A fresh estate is born owing no container-centroid rebuild: every
    /// source arrives through a keyed fold (the encode rider, the span
    /// batches), so taking it through capture, the encode drain and a span
    /// settle runs no full rebuild, and its centroids are the ones a full
    /// rebuild computes. A missing refresh token on first open and the census
    /// after each capture must not mark a fresh estate as owing a full rebuild.
    /// Twin of Rust `a_fresh_estate_settles_without_a_full_centroid_rebuild`.
    @Test("a fresh estate settles without a full centroid rebuild, and its centroids equal a rebuild's")
    func freshEstateSettlesWithoutAFullRebuild() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("fresh-centroids-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: root) }
        let (kit, handle) = try await openDrainEstate(root, drawers: 0, now: Self.now)
        // The container read answers through the span rerank source: the
        // query encoder and the span rows, as `mootx01 serve` wires them.
        let vectorStore = try #require(await kit.vectorStores[handle])
        await kit.registerSpanRerank(SpanEncoderQuerySeam(encoder: DrainStubEncoder()),
            spanVectors: SynapseSpanVectorReader(store: vectorStore), head: 30, for: handle)
        #expect(try await !kit.containerCentroidsOwed(handle), "an estate born empty owes nothing")
        _ = try await kit.dutyDebt(.spanEncode, in: handle, now: Date())
        let frames = (0..<130).map { i in
            CaptureFrame(content: "fresh drawer \(i) harbour ferry tide lantern", channel: .typed,
                room: "room-\(i % 5)", latticeAnchor: .udc("000"), addedBy: "drain",
                embeddingModelID: "deterministic", sensitivity: .normal, wing: "bench")
        }
        _ = try await kit.captureBatch(handle, frames, now: Self.now.addingTimeInterval(1_200))
        _ = try await kit.dutyDebt(.spanEncode, in: handle, now: Date())
        #expect(try await !kit.containerCentroidsOwed(handle), "a capture owes no rebuild: its vectors fold keyed")
        try await encodeAll(kit, handle)
        let rebuilds = RebuildCounter()
        await kit.setCentroidRebuildProgressObserver(handle) { _ in rebuilds.add() }
        _ = try await kit.payDutyUntilSettled(.spanEncode, in: handle, now: Date())
        #expect(rebuilds.count == 0, "the span settle ran no full rebuild")
        #expect(try await !kit.containerCentroidsOwed(handle))

        func read() async throws -> [(String, Double)] {
            try await kit.queryContainerSignal(handle, query: "fresh drawer harbour ferry", limit: 16).items.map { ($0.id, $0.score) }
        }
        let folded = try await read()
        #expect(!folded.isEmpty, "the folded centroids answer a container read")
        _ = try await kit.rebuildAllContainerCentroidLanes(handle, now: Date())
        let rebuilt = try await read()
        #expect(folded.map(\.0) == rebuilt.map(\.0), "the same containers in the same order")
        #expect(zip(folded, rebuilt).allSatisfy { abs($0.1 - $1.1) < 1e-4 }, "\(folded) vs \(rebuilt)")
        try await kit.close(handle)
    }
}
