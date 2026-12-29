import Foundation
import Testing
@testable import MootInstallerCore

@Suite("Binary placement over the postinstall's PATH link and the installer's own sibling links")
struct PlaceBinaryPreplacedLinksTests {
    @Test func placeBinaryAcceptsPostinstallLinks() throws {
        let fm = FileManager.default
        let home = fm.temporaryDirectory.resolvingSymlinksInPath()
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        try fm.createDirectory(at: home, withIntermediateDirectories: true)
        defer { try? fm.removeItem(at: home) }

        let dest = MootPaths.installedBinaryURL(homeDirectory: home)
        let entry = MootPaths.binarySymlinkURL(homeDirectory: home)
        let proxy = MootPaths.proxySymlinkURL(homeDirectory: home)
        let botLink = MootPaths.botLinkSymlinkURL(homeDirectory: home)
        try fm.createDirectory(at: dest.deletingLastPathComponent(), withIntermediateDirectories: true)
        try fm.createDirectory(at: entry.deletingLastPathComponent(), withIntermediateDirectories: true)
        try Data("placed binary\n".utf8).write(to: dest)
        try fm.createSymbolicLink(at: entry, withDestinationURL: dest)
        try fm.createSymbolicLink(atPath: proxy.path, withDestinationPath: "mootx01")
        try fm.createSymbolicLink(atPath: botLink.path, withDestinationPath: "mootx01")

        let placed = try Installer.placeBinary(sourcePath: entry.path, homeDirectory: home)

        #expect(placed == dest.path)
        #expect(try Data(contentsOf: dest) == Data("placed binary\n".utf8))
        #expect(Installer.resolvePathWrapper(entry.resolvingSymlinksInPath()).path == dest.path)
        #expect(try fm.destinationOfSymbolicLink(atPath: proxy.path) == "mootx01")
        #expect(try fm.destinationOfSymbolicLink(atPath: botLink.path) == "mootx01")
    }
}
