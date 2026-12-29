// Past 150 lines: the fixed values, shared vectors and setup for CorpusErasurePhaseBTests's tests; one file keeps the helpers its tests share.

import CorpusKitProviders
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import Testing

@testable import CorpusKit

extension CorpusErasurePhaseBTests {
    // MARK: - Fixed values

    /// A source-only key that omits the fact's stamp. The inbound seam must refuse it;
    /// valid erasure keys include both source and stamp (S-250).
    static let legacyErasureKey = UUID(uuidString: "95429CD6-EEF6-BB52-51ED-2FC3F9B7EDC9")!

    /// A filler source that seeds the live chunk clock before a frontier is recorded.
    static let sourceSeed = "source-seed"
    /// A source absent from the import input; allocation must not newly raise the clock to its fact.
    static let sourceU = "source-U"

    /// The local expunge frontier of source-S (fixtures c8, c9, c10): physical 1800000100000 ms.
    static let localExpungeFrontier = HLC(physicalTime: 1_800_000_100_000, logicalCount: 0, nodeID: 1)
    /// A frontier above the instant an expunge at `tExpunge` runs, so the clock must be raised to mint.
    static let laterFrontier = HLC(physicalTime: 1_800_000_500_000, logicalCount: 0, nodeID: 1)
    /// A frontier for `sourceU` above `localExpungeFrontier` and below `laterFrontier`.
    static let unrelatedFrontier = HLC(physicalTime: 1_800_000_200_000, logicalCount: 0, nodeID: 1)

    // MARK: - Shared vectors

    /// The identity fixture, decoded as written.
    struct IdentityVectors: Decodable, Sendable {
        struct Frontier: Decodable, Sendable {
            let physicalTime: Int64
            let logicalCount: Int32
            let nodeId: Int32
        }

        struct Erasure: Decodable, Sendable {
            let name: String
            let sourceId: String
            let physicalTime: Int64
            let logicalCount: Int32
            let nodeId: Int32
            let expectedUuid: UUID
        }

        struct Chunk: Decodable, Sendable {
            let name: String
            let sourceId: String
            let startOffset: Int
            let text: String
            let frontier: Frontier?
            let expectedUuid: UUID
        }

        let erasureVectors: [Erasure]
        let chunkVectors: [Chunk]
    }

    func loadVectors() throws -> IdentityVectors {
        let url = try #require(Bundle.module.url(
            forResource: "corpus_erasure_identity_vectors", withExtension: "json",
            subdirectory: "SharedVectors"))
        let decoder = JSONDecoder()
        decoder.keyDecodingStrategy = .convertFromSnakeCase
        return try decoder.decode(IdentityVectors.self, from: Data(contentsOf: url))
    }

    func erasureVector(_ name: String) throws -> IdentityVectors.Erasure {
        let vectors = try loadVectors()
        return try #require(vectors.erasureVectors.first { $0.name == name }, "fixture has no \(name)")
    }

    func chunkVector(_ name: String) throws -> IdentityVectors.Chunk {
        let vectors = try loadVectors()
        return try #require(vectors.chunkVectors.first { $0.name == name }, "fixture has no \(name)")
    }

    /// The HLC a fixture erasure names.
    func fixtureStamp(_ vector: IdentityVectors.Erasure) -> HLC {
        HLC(physicalTime: vector.physicalTime, logicalCount: vector.logicalCount, nodeID: vector.nodeId)
    }

    // MARK: - Delivery and shipping

    /// Deliver one inbound row through the CorpusKit inbound seam, as an engine's
    /// `upsertSync` on `id` does.
    func deliver(_ table: String, _ values: [String: TypedValue], to storage: any Storage) async throws {
        let seam = CorpusKitSync.inboundStorage(wrapping: storage)
        _ = try await seam.rowStore.upsertSync(table: table, values: values, conflictColumns: ["id"])
    }

    /// An erasure row as a sender ships it: key, source and full-width stamp.
    func erasureValues(id: UUID, source: String, stamp: HLC) -> [String: TypedValue] {
        [
            "id": .uuid(id),
            "source_id": .text(source),
            "physical_time": .int(stamp.physicalTime),
            "logical_count": .int(Int64(stamp.logicalCount)),
            "node_id": .int(Int64(stamp.nodeID))
        ]
    }

    /// Ship every erasure row `sender` holds to `receiver`, as stored.
    func shipErasures(from sender: Device, to receiver: Device) async throws {
        for row in try await erasureRows(sender.storage) {
            try await deliver("corpus_erasures", row.values, to: receiver.storage)
        }
    }

    /// Ship chunk rows as the sender read them (full values, text included).
    func shipChunks(_ rows: [StorageRow], to receiver: Device) async throws {
        for row in rows {
            try await deliver("chunks", row.values, to: receiver.storage)
        }
    }

    /// The error `body` throws, or nil when it returns.
    func thrownError(_ body: () async throws -> Void) async -> (any Error)? {
        do {
            try await body()
            return nil
        } catch {
            return error
        }
    }

    /// The value `body` returns, and the error it throws when it does not return.
    func outcome<T>(_ body: () async throws -> T) async -> (value: T?, error: (any Error)?) {
        do {
            return (try await body(), nil)
        } catch {
            return (nil, error)
        }
    }

    /// The erasure rows, read before and after an expunge with no chunks of S, where
    /// a live fact above the clock is already held. The minted fact is new and above
    /// the held one, and the held row keeps its key and stamp.
    func expectExpungeMintsAboveHeldFact(_ device: Device) async throws {
        try await device.corpus.ingest(textT, sourceID: sourceT, now: tIngest)
        let store = CorpusErasureStore(storage: device.storage)
        try await store.recordErasure(sourceID: sourceS, stamp: Self.laterFrontier)
        let before = try await erasureRows(device.storage)

        try await device.corpus.expunge(sourceID: sourceS, now: tExpunge)

        let after = try await erasureRows(device.storage)
        #expect(after.count == before.count + 1, "expected one new erasure row, found \(after.count - before.count)")
        #expect(uuidSet(before).isSubset(of: uuidSet(after)), "a held erasure row lost its key")
        let stamps = try await store.allErasures().filter { $0.sourceID == sourceS }.map { $0.stamp }
        #expect(stamps.contains(Self.laterFrontier), "the held fact is no longer held with its stamp")
        #expect((stamps.max() ?? Self.laterFrontier) > Self.laterFrontier, "the expunge minted no stamp above the held fact")
    }

    /// Expunge at the packed top with no chunks of S. The mint refuses with
    /// counterExhausted and writes no fact. The refusal holds for a later allocation
    /// in this incarnation and after a reopen, which reseeds the clock from the
    /// durable fact, and the fact rows are unchanged throughout.
    func expectTerminalExpungeRefusesAndHoldsRows(_ device: Device) async throws {
        let terminal = try erasureVector("e6_packed_maximum_stamp")
        try await device.corpus.ingest(textT, sourceID: sourceT, now: tIngest)
        try await CorpusErasureStore(storage: device.storage)
            .recordErasure(sourceID: sourceS, stamp: fixtureStamp(terminal))
        let before = try await erasureRows(device.storage)

        let refusedMint = await thrownError {
            try await device.corpus.expunge(sourceID: sourceS, now: tExpunge)
        }
        #expect(refusedMint as? CorpusKitError == .counterExhausted,
                "the terminal expunge did not refuse: \(String(describing: refusedMint))")
        let afterMint = try await erasureRows(device.storage)
        #expect(uuidSet(afterMint) == uuidSet(before) && afterMint.count == before.count,
                "the refused expunge changed the durable fact rows")

        let refusedAllocation = await thrownError {
            try await device.corpus.ingest(textT, sourceID: sourceT, now: tReingest)
        }
        #expect(refusedAllocation as? CorpusKitError == .counterExhausted,
                "the clock was reset: a later allocation did not refuse: \(String(describing: refusedAllocation))")

        let reopened = try await reopen(device)
        let refusedAfterReopen = await thrownError {
            try await reopened.corpus.ingest(textT, sourceID: sourceT, now: tReingest)
        }
        #expect(refusedAfterReopen as? CorpusKitError == .counterExhausted,
                "the refusal did not survive a reopen: \(String(describing: refusedAfterReopen))")
    }

    /// A chunk row for `source` at the true physical top with `logical` (a raw
    /// write, as ChunkClockRefusalTests seeds the clock). A reopen seeds the chunk
    /// clock from it.
    func seedTopChunk(_ device: Device, source: String, logical: Int64) async throws {
        _ = try await device.storage.rowStore.insert(table: "chunks", values: [
            "id": .uuid(UUID()),
            "source_id": .text(source),
            "start_offset": .int(0),
            "length": .int(3),
            "text": .text("top"),
            "hlc": .hlc(HLC(physicalTime: 1, logicalCount: 0, nodeID: 1)),
            "metadata": .json(Data("{}".utf8)),
            "created_at": .timestamp(Date(timeIntervalSince1970: 0)),
            "physical_time": .int(Int64.max),
            "logical_count": .int(logical),
            "node_id": .int(1)
        ])
    }
}
