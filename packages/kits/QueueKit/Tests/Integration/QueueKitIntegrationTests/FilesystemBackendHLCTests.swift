import Foundation
import QueueKit
import QueueKitSharedTestSupport
import SubstrateTypes
import Testing

@Suite struct FilesystemBackendHLCTests {
    let root: URL

    init() throws {
        root = try makeQueueRoot()
    }

    private func backend(physical: Int64, logical: Int32) throws -> FilesystemBackend {
        try FilesystemBackend(
            root: root,
            hlcGenerator: HLCGenerator(nodeID: 7, lastPhysical: physical, lastLogical: logical))
    }

    private func writeAndDrain(_ ids: [String], on fs: FilesystemBackend) async throws {
        for id in ids {
            try await fs.write(Job(
                id: JobID(rawValue: id), streamID: StreamID(rawValue: "stream"),
                submittedAt: HLC(physicalTime: 1, logicalCount: 0, nodeID: 1),
                priority: 50, payload: Data(), extensions: [:]))
        }
        let claimed = try await fs.drainAvailable(limit: 100_000)
        #expect(Set(claimed.map { $0.job.id.rawValue }) == Set(ids))
    }

    private func files(_ directory: String) throws -> [String] {
        try FileManager.default.contentsOfDirectory(
            atPath: root.appendingPathComponent(directory).path)
    }

    private func signal(_ id: String) throws -> SignalFile {
        let data = try Data(contentsOf: root.appendingPathComponent("done/\(id).signal"))
        return try WireFormat.decoder.decode(SignalFile.self, from: data)
    }

    @Test func completeCarriesCounterIntoNextMillisecond() async throws {
        defer { try? FileManager.default.removeItem(at: root) }
        let fs = try backend(physical: 4_102_444_800_000, logical: Int32.max)
        try await writeAndDrain(["a"], on: fs)
        try await fs.complete(JobID(rawValue: "a"), status: .done, artifacts: [])
        #expect(try signal("a").completedAt == HLC(
            physicalTime: 4_102_444_800_001, logicalCount: 0, nodeID: 7))
    }

    @Test func completeRefusesExhaustedCounter() async throws {
        defer { try? FileManager.default.removeItem(at: root) }
        let fs = try backend(physical: Int64.max, logical: Int32.max)
        try await writeAndDrain(["a"], on: fs)
        let jobFile = try #require(files("cur").first)
        for _ in 0..<2 {
            do {
                try await fs.complete(JobID(rawValue: "a"), status: .done, artifacts: [])
                Issue.record("Expected counter exhaustion")
            } catch QueueError.counterExhausted {}
            #expect(try !files("done").contains("a.signal"))
            #expect(try files("cur").contains(jobFile))
            #expect(try files("tmp").isEmpty)
        }
    }

    @Test func completeBatchCarriesCounterIntoNextMillisecond() async throws {
        defer { try? FileManager.default.removeItem(at: root) }
        let fs = try backend(physical: 4_102_444_800_000, logical: Int32.max - 1)
        try await writeAndDrain(["a", "b"], on: fs)
        let count = try await fs.completeBatch([
            (jobID: JobID(rawValue: "a"), status: .done),
            (jobID: JobID(rawValue: "b"), status: .done),
        ])
        #expect(count == 2)
        #expect(try signal("a").completedAt == HLC(
            physicalTime: 4_102_444_800_000, logicalCount: Int32.max, nodeID: 7))
        #expect(try signal("b").completedAt == HLC(
            physicalTime: 4_102_444_800_001, logicalCount: 0, nodeID: 7))
    }

    @Test func completeBatchRefusesExhaustedCounterAtThatJob() async throws {
        defer { try? FileManager.default.removeItem(at: root) }
        let fs = try backend(physical: Int64.max, logical: Int32.max - 1)
        try await writeAndDrain(["a", "b"], on: fs)
        let cur = try files("cur")
        let aFile = try #require(cur.first { $0.hasSuffix("-a") })
        let bFile = try #require(cur.first { $0.hasSuffix("-b") })
        do {
            _ = try await fs.completeBatch([
                (jobID: JobID(rawValue: "a"), status: .done),
                (jobID: JobID(rawValue: "b"), status: .done),
            ])
            Issue.record("Expected counter exhaustion at b")
        } catch QueueError.counterExhausted {}
        #expect(try signal("a").completedAt == HLC(
            physicalTime: Int64.max, logicalCount: Int32.max, nodeID: 7))
        #expect(try files("done").contains(aFile))
        #expect(try !files("done").contains("b.signal"))
        #expect(try files("cur").contains(bFile))
        #expect(try files("tmp").isEmpty)
        do {
            _ = try await fs.completeBatch([(jobID: JobID(rawValue: "b"), status: .done)])
            Issue.record("Expected counter exhaustion on retry")
        } catch QueueError.counterExhausted {}
        #expect(try !files("done").contains("b.signal"))
        #expect(try files("cur").contains(bFile))
        #expect(try files("tmp").isEmpty)
    }
}
