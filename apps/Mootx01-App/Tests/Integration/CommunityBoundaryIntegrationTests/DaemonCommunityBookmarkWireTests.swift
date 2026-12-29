#if os(macOS)
import AriaMCPWire
import Foundation
import MootCommunityGateway
@testable import MootCommunityUI
import Testing

@Suite("Community daemon bookmark wire")
struct DaemonCommunityBookmarkWireTests {
    @Test("Each selection creates plain bookmarks", arguments: BookmarkFlow.allCases)
    func plainOptions(flow: BookmarkFlow) async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }

        let result = try await runBookmarkFlow(flow, root: root)
        let expectedCount = flow == .vault ? 2 : 1
        #expect(result.options == Array(repeating: [], count: expectedCount))
    }

    @Test("Every sent bookmark resolves to its selected folder", arguments: BookmarkFlow.allCases)
    func roundTrip(flow: BookmarkFlow) async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }

        let result = try await runBookmarkFlow(flow, root: root)
        #expect(result.sent.count == result.expectedFolders.count)
        for (index, folder) in result.expectedFolders.enumerated() {
            let encoded = try #require(result.sent.indices.contains(index) ? result.sent[index] : nil)
            let data = try #require(Data(base64Encoded: encoded))
            var stale = false
            let resolved = try URL(
                resolvingBookmarkData: data, options: [.withoutUI], relativeTo: nil,
                bookmarkDataIsStale: &stale
            )
            #expect(resolved.resolvingSymlinksInPath().standardizedFileURL.path
                == folder.resolvingSymlinksInPath().standardizedFileURL.path)
        }
    }

    @Test("Transfer plans resend the selected bookmark", arguments: [BookmarkFlow.importTransfer, .exportTransfer])
    func resend(flow: BookmarkFlow) async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }

        let result = try await runBookmarkFlow(flow, root: root)
        #expect(result.sent.count == 2)
        let first = try #require(result.sent.first.flatMap { Data(base64Encoded: $0) })
        let second = try #require(result.sent.last.flatMap { Data(base64Encoded: $0) })
        #expect(first == second)
    }
}
#endif
