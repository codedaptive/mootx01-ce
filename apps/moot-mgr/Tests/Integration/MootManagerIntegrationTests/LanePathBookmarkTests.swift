import Foundation
import Testing
@testable import MootManager

@Suite struct LanePathBookmarkTests {
    enum Failure: Error { case failed }

    @Test func existingFolderEncodesBookmarkAndDisplayName() throws {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        let result = try #require(LanePathBookmark.encoded(forPath: folder.path, make: { _ in Data([0, 1, 2, 255]) }))
        #expect(result.bookmark == "AAEC/w==")
        #expect(Data(base64Encoded: result.bookmark) == Data([0, 1, 2, 255]))
        #expect(result.displayName == folder.lastPathComponent)
    }

    @Test func invalidPathsAndFailedBookmarkAreRejected() throws {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        #expect(LanePathBookmark.encoded(forPath: "", make: { _ in Data([1]) }) == nil)
        #expect(LanePathBookmark.encoded(forPath: "relative/folder", make: { _ in Data([1]) }) == nil)
        #expect(LanePathBookmark.encoded(forPath: folder.appendingPathComponent("missing").path, make: { _ in Data([1]) }) == nil)
        #expect(LanePathBookmark.encoded(forPath: folder.path, make: { _ in throw Failure.failed }) == nil)
        #expect(LanePathBookmark.encoded(forPath: folder.path, make: { _ in Data() }) == nil)
    }
}
