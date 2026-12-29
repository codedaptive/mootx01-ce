import Testing
import Foundation
@testable import MootInstallerCore

extension InstallerTests {
    enum RemovePlacedBinaryRow: String, CaseIterable, Sendable {
        case placedBinary, nothingInstalled, danglingTreeLink, wrapperDirectories
    }

    @Test("removePlacedBinary: what it removes, what it leaves, what it returns", arguments: RemovePlacedBinaryRow.allCases)
    func removePlacedBinary(_ row: RemovePlacedBinaryRow) throws {
        let fm = FileManager.default
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let tree = home.appendingPathComponent(".mootx01", isDirectory: true)
        let localBin = home.appendingPathComponent(".local/bin", isDirectory: true)

        switch row {
        case .placedBinary:
            let source = try makeFakeBinary()
            defer { try? fm.removeItem(at: source) }
            _ = try Installer.placeBinary(sourcePath: source.path, homeDirectory: home)

            #expect(try Installer.removePlacedBinary(installTree: tree) == [])
            #expect(!fm.fileExists(atPath: home.path + "/.mootx01/bin/mootx01"))
            #expect(!fm.fileExists(atPath: home.path + "/.mootx01"))
            #expect((try? fm.destinationOfSymbolicLink(atPath: localBin.path + "/mootx01")) == nil)
            #expect(!fm.fileExists(atPath: localBin.path + "/mootx01"))
        case .nothingInstalled:
            #expect(try Installer.removePlacedBinary(installTree: tree) == [])
        case .danglingTreeLink:
            try fm.createSymbolicLink(atPath: tree.path, withDestinationPath: home.path + "/gone")

            #expect(try Installer.removePlacedBinary(installTree: tree) == [])
            #expect(try fm.destinationOfSymbolicLink(atPath: home.path + "/.mootx01") == home.path + "/gone")
        case .wrapperDirectories:
            try fm.createDirectory(at: tree.appendingPathComponent("bin"), withIntermediateDirectories: true)
            for name in ["mootx01", "moot-mgr"] {
                try fm.createDirectory(at: localBin.appendingPathComponent(name), withIntermediateDirectories: true)
                try Data("keep".utf8).write(to: localBin.appendingPathComponent(name + "/inside"))
            }

            #expect(try Installer.removePlacedBinary(installTree: tree).map(\.path)
                == [localBin.path + "/mootx01", localBin.path + "/moot-mgr"])
            #expect(try Data(contentsOf: localBin.appendingPathComponent("mootx01/inside")) == Data("keep".utf8))
            #expect(try Data(contentsOf: localBin.appendingPathComponent("moot-mgr/inside")) == Data("keep".utf8))
            #expect(!fm.fileExists(atPath: home.path + "/.mootx01"))
        }
    }
}
