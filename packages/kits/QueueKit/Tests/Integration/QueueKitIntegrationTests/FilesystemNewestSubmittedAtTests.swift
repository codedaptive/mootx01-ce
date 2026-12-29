// FilesystemNewestSubmittedAtTests.swift
//
// `newestSubmittedAt(stream:)` on FilesystemBackend over real maildir files in
// a temporary directory: the greatest `submittedAt` among the stream's jobs in
// new/, claim/ and cur/, nil when it has none, read without moving any file.
// Fixtures: QueueKitIntegrationTestSupport.swift.

import Foundation
import QueueKit
import QueueKitSharedTestSupport
import SubstrateTypes
import Testing

@Suite struct FilesystemNewestSubmittedAtTests {
    let root: URL

    init() throws {
        root = try makeQueueRoot()
    }

    private func backend() throws -> FilesystemBackend {
        try FilesystemBackend(
            root: root, hlcGenerator: HLCGenerator(nodeID: 7, lastPhysical: 1, lastLogical: 0))
    }

    private func listings() throws -> [String: [String]] {
        try Dictionary(uniqueKeysWithValues: ["new", "claim", "cur", "done"].map { dir in
            (dir, try FileManager.default.contentsOfDirectory(
                atPath: root.appendingPathComponent(dir).path).sorted())
        })
    }

    @Test(arguments: FilesystemNewestCase.allCases)
    func newestSubmittedAt(_ shape: FilesystemNewestCase) async throws {
        defer { try? FileManager.default.removeItem(at: root) }
        let fs = try backend()
        try await shape.build(fs)
        #expect(try await fs.newestSubmittedAt(stream: streamA) == shape.expected)
    }

    @Test func readMovesNothing() async throws {
        defer { try? FileManager.default.removeItem(at: root) }
        let fs = try backend()
        try await fs.write(job("a1", streamA, stamp(100, 0, 1)))
        _ = try await fs.drainAvailable(stream: streamA, limit: 100)
        try await fs.write(job("a2", streamA, stamp(200, 0, 1)))
        try await fs.write(job("a3", streamA, stamp(300, 0, 1)))
        try await fs.write(job("b1", streamB, stamp(400, 0, 1)))
        let before = try listings()
        #expect(before["new"]?.count == 3)
        #expect(before["cur"]?.count == 1)

        #expect(try await fs.newestSubmittedAt(stream: streamA) == stamp(300, 0, 1))

        #expect(try listings() == before)
        #expect(try await fs.pendingCount(stream: streamA) == 2)
        #expect(try await fs.inFlight().map(\.id.rawValue) == ["a1"])
        let drained = try await fs.drainAvailable(stream: streamA, limit: 100)
        #expect(drained.map(\.job.id.rawValue) == ["a2", "a3"])
    }
}
