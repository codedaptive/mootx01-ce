// InstalledShareIntegrationTests.swift — the installed-share resolver with real files.

import Foundation
import Testing
@testable import MootProductIdentity
import MootProductIdentityTestSupport

@Suite("installed share, real files")
struct InstalledShareIntegrationTests {
    private func executable(_ url: URL) throws -> URL {
        try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try Data("x".utf8).write(to: url)
        return url
    }

    /// An existing executable reached through /tmp retains realpath's /private spelling.
    @Test func anExistingTmpExecutablePreservesTheCanonicalPathString() throws {
        let name = "installed-share-canonical-\(UUID().uuidString)"
        let root = URL(fileURLWithPath: "/tmp/\(name)", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let placed = try executable(root.appendingPathComponent("bin/mootx01"))
        try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: placed.path)
        #expect(placed.path == "/tmp/\(name)/bin/mootx01")
        #expect(FileManager.default.isExecutableFile(atPath: placed.path))

        let actual = MootProductIdentity.InstalledShare.installDirectory(executableURL: placed).path
        let expected = "/private/tmp/\(name)/bin"
        #expect(actual == expected)
    }

    @Test("a link to the placed binary answers the placed share")
    func aLinkToThePlacedBinaryAnswersThePlacedShare() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let root = try canonicalDirectory(in: scratch)
        let placed = try executable(root.appendingPathComponent("home/.mootx01/bin/mootx01"))
        let launcher = root.appendingPathComponent("home/.local/bin/mootx01")
        try FileManager.default.createDirectory(at: launcher.deletingLastPathComponent(), withIntermediateDirectories: true)
        try FileManager.default.createSymbolicLink(at: launcher, withDestinationURL: placed)
        try FileManager.default.createDirectory(at: root.appendingPathComponent("home/.local/share/mootx01/models/m"),
                                                withIntermediateDirectories: true)

        #expect(MootProductIdentity.InstalledShare.shareDirectory(executableURL: launcher).path
            == root.appendingPathComponent("home/.mootx01/share/mootx01").path)
        let directories = MootProductIdentity.InstalledShare.modelSearchDirectories(
            modelID: "m", configurationDirectory: root.appendingPathComponent("config"), executableURL: launcher)
        #expect(directories.last?.path == root.appendingPathComponent("home/.mootx01/share/mootx01/models/m").path)
    }

    @Test("a bundle executable belongs to the directory holding the bundle")
    func aBundleExecutableBelongsToTheDirectoryHoldingTheBundle() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let root = try canonicalDirectory(in: scratch)
        let cli = try executable(root.appendingPathComponent("bin/mootx01"))
        let bundled = try executable(root.appendingPathComponent("bin/Mootx01DaemonProvider.app/Contents/MacOS/Mootx01DaemonProvider"))
        let notABundle = try executable(root.appendingPathComponent("bin/Plain/Contents/MacOS/tool"))
        let bin = root.appendingPathComponent("bin").path
        #expect(MootProductIdentity.InstalledShare.installDirectory(executableURL: cli).path == bin)
        #expect(MootProductIdentity.InstalledShare.installDirectory(executableURL: bundled).path == bin)
        #expect(MootProductIdentity.InstalledShare.modelsDirectory(executableURL: bundled).path
            == root.appendingPathComponent("share/mootx01/models").path)
        #expect(MootProductIdentity.InstalledShare.installDirectory(executableURL: notABundle).path
            == root.appendingPathComponent("bin/Plain/Contents/MacOS").path)
        #expect(MootProductIdentity.InstalledShare.mootaiExecutable(executableURL: cli).path == bin + "/mootai")
        #expect(MootProductIdentity.InstalledShare.mootaiExecutable(executableURL: bundled).path == bin + "/mootai")
    }

    @Test func anExistingRelativeInputResolvesItsLinkBeforeFoldingDotDot() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let root = try canonicalDirectory(in: scratch)
        try FileManager.default.createDirectory(at: root.appendingPathComponent("b/sub", isDirectory: true),
                                                withIntermediateDirectories: true)
        _ = try executable(root.appendingPathComponent("b/x/mootx01"))
        try FileManager.default.createDirectory(at: root.appendingPathComponent("a", isDirectory: true),
                                                withIntermediateDirectories: true)
        try FileManager.default.createSymbolicLink(at: root.appendingPathComponent("a/link"),
                                                   withDestinationURL: root.appendingPathComponent("b/sub"))
        #expect(!FileManager.default.fileExists(atPath: root.appendingPathComponent("a/x").path))

        let depth = try canonicalPath(FileManager.default.currentDirectoryPath).split(separator: "/").count
        let relative = String(repeating: "../", count: depth) + String(root.path.dropFirst()) + "/a/link/../x/mootx01"
        let input = URL(fileURLWithPath: relative)
        #expect(input.baseURL != nil)
        #expect(MootProductIdentity.InstalledShare.installDirectory(executableURL: input).path
            == root.appendingPathComponent("b/x").path)
    }

    @Test func anExistingAbsoluteInputInAURLWithABaseAnswersItsCanonicalDirectory() throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let root = try canonicalDirectory(in: scratch)
        _ = try executable(root.appendingPathComponent("bin/mootx01"))
        _ = try executable(root.appendingPathComponent("b/x/mootx01"))
        try FileManager.default.createDirectory(at: root.appendingPathComponent("b/sub", isDirectory: true),
                                                withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: root.appendingPathComponent("a", isDirectory: true),
                                                withIntermediateDirectories: true)
        try FileManager.default.createSymbolicLink(at: root.appendingPathComponent("a/link"),
                                                   withDestinationURL: root.appendingPathComponent("b/sub"))
        #expect(!FileManager.default.fileExists(atPath: root.appendingPathComponent("a/x").path))

        let base = URL(fileURLWithPath: "/perkins-base/", isDirectory: true)
        let plain = try #require(URL(string: root.path + "/bin/mootx01", relativeTo: base))
        let linked = try #require(URL(string: root.path + "/a/link/../x/mootx01", relativeTo: base))
        #expect(plain.baseURL != nil && linked.baseURL != nil)
        #expect(MootProductIdentity.InstalledShare.installDirectory(executableURL: plain).path
            == root.appendingPathComponent("bin").path)
        #expect(MootProductIdentity.InstalledShare.installDirectory(executableURL: linked).path
            == root.appendingPathComponent("b/x").path)
    }
}
