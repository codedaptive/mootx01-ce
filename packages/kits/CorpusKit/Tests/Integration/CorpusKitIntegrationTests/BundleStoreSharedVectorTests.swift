// BundleStore's chunk HLC backfill against the shared cross-port vector file
// (SharedVectors/chunk_hlc_backfill_vectors_v1.json), read from the bundle.

import CorpusKit
import Foundation
import SubstrateTypes
import Testing

private struct ChunkHLCBackfillVectors: Decodable {
    struct Vector: Decodable {
        let name: String
        let packed: String
        let packed_i64: Int64
        let created_at_ms: Int64
        let now_ms: Int64
        let now_fraction_us: Int64?
        let physical_time: Int64
        let logical_count: Int32
        let node_id: Int32
    }
    let vectors: [Vector]
}

@Suite("BundleStore shared vectors")
struct BundleStoreSharedVectorTests {

    @Test func chunkHLCBackfillMatchesSharedVectors() throws {
        let url = try #require(Bundle.module.url(
            forResource: "chunk_hlc_backfill_vectors_v1", withExtension: "json", subdirectory: "SharedVectors"))
        let vectors = try JSONDecoder().decode(ChunkHLCBackfillVectors.self, from: Data(contentsOf: url)).vectors
        #expect(vectors.count == 8)
        for vector in vectors {
            let packed = try #require(UInt64(vector.packed))
            #expect(UInt64(bitPattern: vector.packed_i64) == packed, "\(vector.name)")
            let fraction = vector.now_fraction_us ?? 0
            let nowSeconds = Double(vector.now_ms) / 1000
            let stamp = BundleStore.deriveChunkHLC(
                packed: packed,
                createdAt: Date(timeIntervalSince1970: Double(vector.created_at_ms) / 1000),
                now: Date(timeIntervalSince1970: fraction == 0
                    ? nowSeconds : nowSeconds + Double(fraction) / 1_000_000))
            #expect(stamp == HLC(physicalTime: vector.physical_time, logicalCount: vector.logical_count,
                                 nodeID: vector.node_id), "\(vector.name)")
        }
        let upper = Date(timeIntervalSince1970: .infinity)
        let lower = Date(timeIntervalSince1970: -.infinity)
        #expect(BundleStore.deriveChunkHLC(packed: 0, createdAt: upper, now: upper)
                == HLC(physicalTime: .max, logicalCount: 0, nodeID: 0))
        #expect(BundleStore.deriveChunkHLC(packed: 1, createdAt: lower, now: lower)
                == HLC(physicalTime: .min, logicalCount: 0, nodeID: 0))
    }
}
