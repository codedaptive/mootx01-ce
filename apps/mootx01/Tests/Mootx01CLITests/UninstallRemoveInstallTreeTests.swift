#if os(macOS)
import Foundation
import Testing
@testable import mootx01

@Suite("uninstall removes the install tree it was given")
struct UninstallRemoveInstallTreeTests {
    enum Row: String, CaseIterable, Sendable {
        case noTree, placedTree, wrapperDirectory
    }

    @Test("the printed line, and what is left on disk", arguments: Row.allCases)
    func removeInstallTree(_ row: Row) throws {
        let scratch = try InstallTreeScratchHome()
        defer { scratch.tearDown() }
        let fm = FileManager.default
        let tree = URL(fileURLWithPath: scratch.tree, isDirectory: true)
        let localBin = scratch.home.appendingPathComponent(".local/bin", isDirectory: true)
        try fm.createDirectory(at: tree.appendingPathComponent("bin"), withIntermediateDirectories: true)
        try fm.createDirectory(at: localBin, withIntermediateDirectories: true)
        try Data("x".utf8).write(to: tree.appendingPathComponent("bin/mootx01"))
        for name in ["mootx01", "moot-mgr", "other-tool"] {
            try Data("x".utf8).write(to: localBin.appendingPathComponent(name))
        }
        if row == .wrapperDirectory {
            try fm.removeItem(at: localBin.appendingPathComponent("mootx01"))
            try fm.createDirectory(at: localBin.appendingPathComponent("mootx01"), withIntermediateDirectories: true)
            try Data("keep".utf8).write(to: localBin.appendingPathComponent("mootx01/inside"))
        }

        var warnings: [String] = []
        switch row {
        case .noTree:
            #expect(UninstallCommand.removeInstallTree(nil, warn: { warnings.append($0) })
                == "  ⓘ Found no absolute home directory; no install tree was removed.")
            #expect(warnings.isEmpty)
            #expect(fm.fileExists(atPath: scratch.tree + "/bin/mootx01"))
            #expect(fm.fileExists(atPath: localBin.path + "/mootx01"))
            #expect(fm.fileExists(atPath: localBin.path + "/moot-mgr"))
        case .placedTree:
            #expect(UninstallCommand.removeInstallTree(tree, warn: { warnings.append($0) }) == "  ✓ Removed placed binaries and PATH entries.")
            #expect(warnings.isEmpty)
            #expect(!fm.fileExists(atPath: scratch.tree))
            #expect(!fm.fileExists(atPath: localBin.path + "/mootx01"))
            #expect(!fm.fileExists(atPath: localBin.path + "/moot-mgr"))
            #expect(fm.fileExists(atPath: localBin.path + "/other-tool"))
        case .wrapperDirectory:
            #expect(UninstallCommand.removeInstallTree(tree, warn: { warnings.append($0) }) == "  ✓ Removed placed binaries and PATH entries.")
            #expect(warnings == ["warning: left \(localBin.appendingPathComponent("mootx01").path): a directory, not a launcher mootx01 placed"])
            #expect(!fm.fileExists(atPath: scratch.tree))
            #expect(fm.fileExists(atPath: localBin.path + "/mootx01/inside"))
            #expect(!fm.fileExists(atPath: localBin.path + "/moot-mgr"))
        }
    }
}
#endif
