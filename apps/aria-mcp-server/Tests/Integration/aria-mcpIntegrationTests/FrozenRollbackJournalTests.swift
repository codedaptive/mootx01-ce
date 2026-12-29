import Testing
import Foundation
@_spi(Testing) import GeniusLocusKit

@Suite struct FrozenRollbackJournalTests: BinaryRunning, EstateFormatFixtures {
    @Test func frozenRollbackJournalEstateKeepsItsMainFile() throws {
        let binary = try #require(Self.binaryPath(), "The test build must provide its aria-mcp executable")
        let scratch = try Self.makeScratch()
        defer { try? FileManager.default.removeItem(at: scratch) }
        let estate = scratch.appendingPathComponent("est/x")
        let provision = try Self.runBinary(binary, arguments: ["--db", estate.path], scratch: scratch,
                                           extraEnvironment: [:], timeout: 180)
        try #require(provision.completed && provision.reason == .exit && provision.status == 0,
                     "provisioning run failed: \(provision.stderr)")

        let database = EstateRecord(name: "x", directory: estate, kind: .transient).databaseURL
        try Self.executeKeepingWAL("PRAGMA journal_mode=DELETE;", at: database)
        let header = try Data(contentsOf: database)
        try #require(header.count >= 20 && Array(header[18...19]) == [1, 1])
        try #require(!FileManager.default.fileExists(atPath: database.path + "-wal"))
        try #require(!FileManager.default.fileExists(atPath: database.path + "-journal"))

        let before = try Self.snapshot(scratch)
        let run = try Self.runBinary(binary, arguments: ["--db", estate.path], scratch: scratch,
                                     extraEnvironment: ["MOOTX01_FROZEN": "1"], timeout: 180)
        let after = try Self.snapshot(scratch)
        let added = after.paths.subtracting(before.paths).sorted()
        let removed = before.paths.subtracting(after.paths).sorted()
        let changed = before.paths.intersection(after.paths).filter { before.files[$0] != after.files[$0] }.sorted()
        #expect(added.isEmpty && removed.isEmpty && changed.isEmpty,
                "frozen run changed scratch: added \(added), removed \(removed), changed \(changed); stderr: \(run.stderr)")
        let afterHeader = try Data(contentsOf: database)
        #expect(Array(afterHeader.dropFirst(18).prefix(2)) == [1, 1])
        #expect(run.completed, "aria-mcp exceeded 180 seconds: \(run.stderr)")
        #expect(run.reason == .exit)
        #expect(run.status == 0, "stderr: \(run.stderr)")
        #expect(run.stderr.contains("ARIA_MCP starting (estate: x [transient]"), "stderr: \(run.stderr)")
    }
}
