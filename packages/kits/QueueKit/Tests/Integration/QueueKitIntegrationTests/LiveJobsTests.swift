import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
@testable import QueueKit
import QueueKitSharedTestSupport

private let streamEncode = StreamID(rawValue: "encode")
private let streamDreaming = StreamID(rawValue: "dreaming")

@Suite("PersistenceKitBackend.liveJobs")
struct LiveJobsTests {

    @Test("returns the stream's claimed and pending jobs and no other stream's")
    func liveJobsAreCurAndNewOfTheStream() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()

        let j1 = sequencedJob(stream: streamEncode, seq: 1)
        let j2 = sequencedJob(stream: streamEncode, seq: 2)
        let j3 = sequencedJob(stream: streamDreaming, seq: 3)
        try await backend.write(j1)
        try await backend.write(j2)
        try await backend.write(j3)
        _ = try await backend.drainAvailable(limit: 100_000)
        let j4 = sequencedJob(stream: streamEncode, seq: 4)
        try await backend.write(j4)

        let live = try await backend.liveJobs(stream: streamEncode)
        #expect(Set(live.map(\.id)) == Set([j1.id, j2.id, j4.id]))

        let facade = QueueKit(backend: backend)
        #expect(try await facade.liveJobs(stream: streamEncode).count == 3)
        #expect(try await facade.liveJobs(stream: streamDreaming).count == 1)
    }

    @Test("returns every live job once during concurrent claims and releases")
    func liveJobsAreExactDuringConcurrentMoves() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        for id in ["job-1", "job-2", "job-3", "job-4", "job-5", "job-6", "job-7", "job-8"] {
            try await backend.write(job(id, streamEncode, stamp(100, 0, 1)))
        }
        try await backend.write(job("other", streamDreaming, stamp(1, 0, 1)))

        try await withThrowingTaskGroup(of: Void.self) { group in
            group.addTask {
                for _ in 0..<1000 {
                    let claimed = try await backend.drainAvailable(stream: streamEncode, limit: 8)
                    for (job, session) in claimed {
                        try await backend.release(job.id, session: session)
                    }
                }
            }
            group.addTask {
                for _ in 0..<1000 {
                    let ids = try await backend.liveJobs(stream: streamEncode).map(\.id.rawValue).sorted()
                    #expect(ids == ["job-1", "job-2", "job-3", "job-4", "job-5", "job-6", "job-7", "job-8"])
                }
            }
            try await group.waitForAll()
        }
    }

    @Test("orders new then cur by all claim-key fields")
    func liveJobsOrderNewThenCurByClaimKey() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        for (id, hlc) in [
            ("cur-late", stamp(500, 0, 1)), ("cur-node2", stamp(400, 1, 2)),
            ("cur-early", stamp(100, 0, 1)), ("cur-node1", stamp(400, 1, 1)),
            ("cur-logical0", stamp(400, 0, 9)), ("done", stamp(50, 0, 1)),
        ] {
            try await backend.write(job(id, streamEncode, hlc))
        }
        _ = try await backend.drainAvailable(stream: streamEncode, limit: 10)
        try await backend.complete(JobID(rawValue: "done"), status: .done, artifacts: [])
        for (id, hlc) in [
            ("new-node2", stamp(300, 1, 2)), ("new-logical0", stamp(300, 0, 9)),
            ("new-node1", stamp(300, 1, 1)), ("new-early", stamp(200, 0, 1)),
        ] {
            try await backend.write(job(id, streamEncode, hlc))
        }
        try await backend.write(job("other", streamDreaming, stamp(1, 0, 1)))

        let ids = try await backend.liveJobs(stream: streamEncode).map(\.id.rawValue)
        #expect(ids == ["new-early", "new-logical0", "new-node1", "new-node2",
                        "cur-early", "cur-logical0", "cur-node1", "cur-node2", "cur-late"])
    }
}
