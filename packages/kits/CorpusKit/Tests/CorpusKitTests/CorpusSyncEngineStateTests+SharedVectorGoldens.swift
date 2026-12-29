import ConvergenceKit
import ConvergenceKitFederation
import CorpusKitTestSupport
import EngramLib
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import SynapseKit
import Testing

import CorpusKit

extension CorpusSyncEngineStateTests {
    // MARK: Shared-vector goldens (S-249 chunk identity, S-250 erasure key)

    /// Every shared chunk vector c1 to c10 derives through the frontier-aware
    /// `Chunk.deriveID(sourceID:startOffset:text:erasureFrontier:)`. A source with no frontier
    /// keeps the three-field name; a frontier adds the fourth field. The expected values are
    /// the fixture's literals, never recomputed here.
    @Test func s249ChunkVectorsDeriveWithTheErasureFrontierToTheSharedLiterals() throws {
        let vectors = try loadSharedVectors()
        #expect(vectors.chunkVectors.count == 10, "the fixture carries \(vectors.chunkVectors.count) chunk vectors")
        for vector in vectors.chunkVectors {
            let frontier = vector.frontier.map {
                HLC(physicalTime: $0.physicalTime, logicalCount: $0.logicalCount, nodeID: $0.nodeId)
            }
            let derived = Chunk.deriveID(sourceID: vector.sourceId, startOffset: vector.startOffset,
                                         text: vector.text, erasureFrontier: frontier)
            #expect(derived == vector.expectedUuid, "\(vector.name): wrong chunk id")
        }
    }

    /// Every shared erasure key e1 to e7 equals
    /// `CorpusErasureStore.erasureUUID(for:stamp:)`: the S-250 key is UUIDv5 over the source and
    /// its stamp. The expected values are the fixture's literals.
    @Test func s250ErasureUUIDWithStampMatchesEverySharedLiteral() throws {
        let vectors = try loadSharedVectors()
        #expect(vectors.erasureVectors.count == 7, "the fixture carries \(vectors.erasureVectors.count) erasure vectors")
        for vector in vectors.erasureVectors {
            let stamp = HLC(physicalTime: vector.physicalTime, logicalCount: vector.logicalCount, nodeID: vector.nodeId)
            let key = CorpusErasureStore.erasureUUID(for: vector.sourceId, stamp: stamp)
            #expect(key == vector.expectedUuid, "\(vector.name): wrong erasure key")
        }
    }
}
