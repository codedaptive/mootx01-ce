import Testing
import Foundation
import SubstrateTypes
@testable import QueueKit
import QueueKitSharedTestSupport

@Suite("Bounded claim passes")
struct BoundedClaimPassesTests {

    @Test func jobsClaimInBoundedPassesInHLCOrder() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        let limit = 901
        _ = try await backend.writeBatch((0..<1_803).reversed().map { indexedJob($0) })

        var seen: [Int64] = []
        var passes = 0
        while true {
            let batch = try await backend.drainAvailable(limit: limit)
            if batch.isEmpty { break }
            passes += 1
            #expect(batch.count <= limit)
            seen += batch.map { $0.job.submittedAt.physicalTime }
            _ = try await backend.completeSession(batch[0].sessionID, status: .done)
        }
        #expect(passes == 3)
        #expect(seen.count == 1_803)
        #expect(seen == seen.sorted())
        #expect(try await backend.pendingCount() == 0)
        #expect(try await backend.inFlightCount() == 0)
    }
}
