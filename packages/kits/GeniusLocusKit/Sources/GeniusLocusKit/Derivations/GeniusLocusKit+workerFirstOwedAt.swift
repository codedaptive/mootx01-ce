import Foundation
import FactExtractionKit
import LatticeLib
import QueueKit
import SubstrateTypes
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    /// Wait age belongs to source revision/work identity, not the status clock.
    func workerFirstOwedAt(work: WorkKey, checkpoints: QueueCheckpointStore, now: Int64) async throws -> Int64 {
        let id = JobID(rawValue: String(try work.digest().prefix(32)))
        let stream = StreamID(rawValue: "lattice-worker-wait")
        if let previous = try await checkpoints.read(id: id, stream: stream) {
            return try JSONDecoder().decode(Int64.self, from: previous)
        }
        let inserted = try await checkpoints.compareAndSwap(id: id, stream: stream, expected: nil,
            payload: JSONEncoder().encode(now), stamp: HLC(physicalTime: now, logicalCount: 0, nodeID: 0))
        if inserted { return now }
        guard let previous = try await checkpoints.read(id: id, stream: stream) else {
            throw DerivationStoreError.invalid("worker wait checkpoint changed")
        }
        return try JSONDecoder().decode(Int64.self, from: previous)
    }
}
