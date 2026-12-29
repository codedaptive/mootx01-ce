import Testing
import Foundation
@testable import aria_mcp

@Suite("aria-mcp holdsEstate regular files")
struct HoldsEstateCountsOnlyRegularFilesTests: BinaryRunning {
    @Test func holdsEstateCountsOnlyRegularFiles() throws {
        let scratch = try Self.makeScratch()
        defer { try? FileManager.default.removeItem(at: scratch) }
        let manager = FileManager.default

        let directory = scratch.appendingPathComponent("directory.sqlite", isDirectory: false)
        try manager.createDirectory(at: directory, withIntermediateDirectories: false)
        let size = (try manager.attributesOfItem(atPath: directory.path))[.size] as? NSNumber
        #expect((size?.int64Value ?? 0) > 0, "the fixture needs a directory whose size is nonzero")
        #expect(!AriaMCPMain.holdsEstate(at: directory))

        let directoryLink = scratch.appendingPathComponent("directory-link.sqlite", isDirectory: false)
        try manager.createSymbolicLink(at: directoryLink, withDestinationURL: directory)
        #expect(!AriaMCPMain.holdsEstate(at: directoryLink))

        let file = scratch.appendingPathComponent("file.sqlite", isDirectory: false)
        #expect(manager.createFile(atPath: file.path, contents: Data("SQLite format 3\0".utf8)))
        #expect(AriaMCPMain.holdsEstate(at: file))

        let fileLink = scratch.appendingPathComponent("file-link.sqlite", isDirectory: false)
        try manager.createSymbolicLink(at: fileLink, withDestinationURL: file)
        #expect(AriaMCPMain.holdsEstate(at: fileLink))

        let empty = scratch.appendingPathComponent("empty.sqlite", isDirectory: false)
        #expect(manager.createFile(atPath: empty.path, contents: Data()))
        #expect(!AriaMCPMain.holdsEstate(at: empty))
        #expect(!AriaMCPMain.holdsEstate(at: scratch.appendingPathComponent("absent.sqlite", isDirectory: false)))
    }
}
