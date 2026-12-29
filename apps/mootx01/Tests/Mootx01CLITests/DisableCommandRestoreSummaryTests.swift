import Foundation
import Testing
@testable import mootx01
import MootInstallerCore

@Suite("Disable harness-memory restore summary")
struct DisableCommandRestoreSummaryTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let locations: [String]
        let listingError: DaemonError?
        let projectsIsFile: Bool
        let expected: [String]
    }

    static let rows = [
        Row(testDescription: "listing failure", locations: [],
            listingError: .refused(code: "estate_unavailable", message: "closed"), projectsIsFile: false,
            expected: [
                "  ✗ estate memories could not be listed: refused(code: \"estate_unavailable\", message: \"closed\")",
                "Restore complete: restored 0, skipped 0, failed 1",
            ]),
        Row(testDescription: "restored and skipped", locations: ["harness/proj/a.md", "harness/x/C:evil.cmd"],
            listingError: nil, projectsIsFile: false,
            expected: ["Restore complete: restored 1, skipped 1, failed 0"]),
        Row(testDescription: "a write failure is not a listing failure", locations: ["harness/proj/a.md"],
            listingError: nil, projectsIsFile: true,
            expected: ["Restore complete: restored 0, skipped 0, failed 1"]),
    ]

    @Test("restoreSummaryLines names a listing failure before the counts", arguments: rows)
    func restoreSummaryLines(row: Row) async throws {
        let home = FileManager.default.temporaryDirectory
            .appendingPathComponent("restore-summary-\(UUID().uuidString)", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: home) }
        let projects = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
        try FileManager.default.createDirectory(at: projects.deletingLastPathComponent(), withIntermediateDirectories: true)
        if row.projectsIsFile { try Data("x".utf8).write(to: projects) }
        let daemon = IngestOfferDaemonStub(
            records: row.locations.enumerated().map { index, location in
                HarnessMemoryRecord(id: "m\(index)", location: location, content: "a\n",
                                    eventTime: Date(timeIntervalSince1970: 0), isSuperseded: false)
            },
            listMemoriesError: row.listingError
        )

        let results = await HarnessMemoryRestore.restoreMemories(
            homeDirectory: home, daemon: daemon, readLine: { nil }, write: { _ in },
            restoreAll: false, yes: true, noRestore: false
        )

        #expect(DisableCommand.restoreSummaryLines(results ?? []) == row.expected)
    }
}
