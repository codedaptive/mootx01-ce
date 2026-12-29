import Foundation
import Testing
@testable import AriaMCP

@Suite(.scratchDirectory) struct VaultToolsExportStampsIntegrationTests {
    @Test func stampsOnlyReceiptPaths() throws {
        let root = ScratchDirectory.active
        for path in ["a.md", "b.md", "c.md"] {
            try Data(path.utf8).write(to: root.appendingPathComponent(path))
        }
        let stamps = try VaultTools.exportStamps(vaultURL: root, writtenPaths: ["a.md", "b.md"])
        #expect(Set(stamps.keys) == Set(["a.md", "b.md"]))
    }

    @Test func hashesRawBytesIncludingBOM() throws {
        let root = ScratchDirectory.active
        try Data([0xef, 0xbb, 0xbf] + Array("hello\n".utf8)).write(to: root.appendingPathComponent("a.md"))
        let stamps = try VaultTools.exportStamps(vaultURL: root, writtenPaths: ["a.md"])
        let stamp = try #require(stamps["a.md"])
        #expect(stamp.sha256 == "42c1e65b2c948bb754efb6ac171319d6e97ecb3d9afd4f20bd91b3ded25183c0")
        #expect(stamp.sha256 != "5891b5b522d5df086d0ff0b110fbd9d21bb4fc7163af34d08286a2e846f6be03")
    }

    @Test func duplicateReceiptPathsProduceOneEntry() throws {
        let root = ScratchDirectory.active
        try Data("note".utf8).write(to: root.appendingPathComponent("a.md"))
        let stamps = try VaultTools.exportStamps(vaultURL: root, writtenPaths: ["a.md", "a.md"])
        #expect(Set(stamps.keys) == Set(["a.md"]))
    }

    @Test func skipsSymlinksAndDirectories() throws {
        let root = ScratchDirectory.active
        try Data("note".utf8).write(to: root.appendingPathComponent("target.md"))
        try FileManager.default.createSymbolicLink(at: root.appendingPathComponent("link.md"),
                                                   withDestinationURL: root.appendingPathComponent("target.md"))
        try FileManager.default.createDirectory(at: root.appendingPathComponent("directory"), withIntermediateDirectories: false)
        let stamps = try VaultTools.exportStamps(vaultURL: root, writtenPaths: ["link.md", "directory", "target.md"])
        #expect(Set(stamps.keys) == Set(["target.md"]))
    }

    @Test func skipsMissingReceiptPath() throws {
        let stamps = try VaultTools.exportStamps(vaultURL: ScratchDirectory.active, writtenPaths: ["missing.md"])
        #expect(stamps.isEmpty)
    }

    @Test func stampsHaveNoDrawerID() throws {
        let root = ScratchDirectory.active
        for path in ["a.md", "b.md"] {
            try Data(path.utf8).write(to: root.appendingPathComponent(path))
        }
        let stamps = try VaultTools.exportStamps(vaultURL: root, writtenPaths: ["a.md", "b.md"])
        #expect(Set(stamps.keys) == Set(["a.md", "b.md"]))
        #expect(stamps.values.allSatisfy { $0.drawerID == nil })
    }

    @Test func stampsNestedPathUnderRelativeKey() throws {
        let root = ScratchDirectory.active
        try FileManager.default.createDirectory(at: root.appendingPathComponent("sub"), withIntermediateDirectories: false)
        try Data("note".utf8).write(to: root.appendingPathComponent("sub/n.md"))
        let stamps = try VaultTools.exportStamps(vaultURL: root, writtenPaths: ["sub/n.md"])
        #expect(Set(stamps.keys) == Set(["sub/n.md"]))
    }
}
