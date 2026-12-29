#if canImport(Darwin)
import Foundation
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKitProviders

@Suite("Core AI compiled cache purge on the default root", .serialized, .processQuiet(.exclusive))
struct CoreAICompiledCachePurgeDefaultRootTests {
    @Test("purge calls the default-root deleter and clears entries", arguments: [
        (deleteFails: false, invalidFolder: false),
        (deleteFails: true, invalidFolder: false),
        (deleteFails: true, invalidFolder: true),
    ])
    func purgePackage(_ row: (deleteFails: Bool, invalidFolder: Bool)) throws {
        let fm = FileManager.default
        let temp = fm.temporaryDirectory.appendingPathComponent("mrk-purge-package-\(UUID().uuidString)")
        let package = temp.appendingPathComponent("package")
        let first = package.appendingPathComponent("member/selector.aimodel")
        let second = package.appendingPathComponent("other/other.aimodel")
        let assets = row.invalidFolder ? [first] : [first, second]
        let root = CoreAICompiledCache.defaultRoot
        let folder = row.invalidFolder ? "../x" : "mrk-purge-test-\(UUID().uuidString)"
        let hex = CompiledCacheFixture.hex
        let versions = ["25B7", "25C1"]
        let createdVersions = versions.filter { !fm.fileExists(atPath: root.appendingPathComponent($0).path) }
        let entries = versions.map { root.appendingPathComponent("\($0)/\(folder)/\(hex)") }
        defer {
            try? fm.removeItem(at: temp)
            if !row.invalidFolder {
                for version in versions { try? fm.removeItem(at: root.appendingPathComponent("\(version)/\(folder)")) }
                for version in createdVersions {
                    let directory = root.appendingPathComponent(version)
                    if let contents = try? fm.contentsOfDirectory(atPath: directory.path), contents.isEmpty {
                        try? fm.removeItem(at: directory)
                    }
                }
            }
        }
        for asset in assets {
            try fm.createDirectory(at: asset, withIntermediateDirectories: true)
            try Data((0..<32).map { UInt8($0) }).write(to: asset.appendingPathComponent("main.hash"))
        }
        if !row.invalidFolder {
            for entry in entries { try fm.createDirectory(at: entry, withIntermediateDirectories: true) }
        }
        let outside = temp.appendingPathComponent("outside/entry")
        try fm.createDirectory(at: outside, withIntermediateDirectories: true)
        let deletions = Deletions(fails: row.deleteFails)
        let counted = try CoreAICompiledCache.purgeCounted(package: package, root: root, folderName: folder,
                                                           deleting: deletions.delete)
        #expect(Set(counted.assets.map(\.standardizedFileURL)) == (row.invalidFolder ? [] : Set(assets.map(\.standardizedFileURL))))
        #expect(counted.entries == (row.invalidFolder ? 0 : 2))
        if row.deleteFails {
            let failure = try #require(counted.failure)
            #expect(failure is CoreAICompiledCache.ClearError)
            if row.invalidFolder {
                let hash = try #require(fm.enumerator(at: first, includingPropertiesForKeys: nil)?.allObjects
                    .compactMap { $0 as? URL }.first { $0.lastPathComponent == "main.hash" })
                let deleteText = CocoaError(.fileWriteNoPermission).localizedDescription
                #expect(String(describing: failure) == "cannot delete the compiled entries of \(hash.deletingLastPathComponent().path): \(deleteText); not a process name")
            }
        } else {
            #expect(counted.failure == nil)
        }
        #expect(Set(deletions.paths) == Set(assets.map(\.standardizedFileURL)))
        #expect(deletions.paths.count == assets.count)
        let publicDeletions = Deletions(fails: row.deleteFails)
        if row.deleteFails {
            #expect(throws: CoreAICompiledCache.ClearError.self) {
                try CoreAICompiledCache.purge(package: package, root: root, folderName: folder, deleting: publicDeletions.delete)
            }
        } else {
            let result = try CoreAICompiledCache.purge(package: package, root: root, folderName: folder,
                                                       deleting: publicDeletions.delete)
            #expect(Set(result.map(\.standardizedFileURL)) == Set(assets.map(\.standardizedFileURL)))
        }
        if !row.invalidFolder { #expect(entries.allSatisfy { !fm.fileExists(atPath: $0.path) }) }
        #expect(fm.fileExists(atPath: outside.path))
    }

    @Test("purge does not count a deleted asset whose cache entry remains")
    func purgeCountedFailedClear() throws {
        let fm = FileManager.default
        let temp = fm.temporaryDirectory.appendingPathComponent("mrk-purge-package-\(UUID().uuidString)")
        let asset = temp.appendingPathComponent("package/member/selector.aimodel")
        let root = CoreAICompiledCache.defaultRoot
        let version = root.appendingPathComponent("25B7")
        let createdVersion = !fm.fileExists(atPath: version.path)
        let folder = "mrk-purge-test-\(UUID().uuidString)"
        let directory = version.appendingPathComponent(folder)
        let entry = directory.appendingPathComponent(CompiledCacheFixture.hex)
        defer {
            try? fm.setAttributes([.posixPermissions: 0o755], ofItemAtPath: directory.path)
            try? fm.removeItem(at: directory)
            if createdVersion, let contents = try? fm.contentsOfDirectory(atPath: version.path), contents.isEmpty {
                try? fm.removeItem(at: version)
            }
            try? fm.removeItem(at: temp)
        }
        try fm.createDirectory(at: asset, withIntermediateDirectories: true)
        try Data((0..<32).map { UInt8($0) }).write(to: asset.appendingPathComponent("main.hash"))
        try fm.createDirectory(at: entry, withIntermediateDirectories: true)
        try fm.setAttributes([.posixPermissions: 0o555], ofItemAtPath: directory.path)
        let deletions = Deletions(fails: false)
        let counted = try CoreAICompiledCache.purgeCounted(package: temp.appendingPathComponent("package"), root: root,
                                                           folderName: folder, deleting: deletions.delete)
        #expect(counted.assets.isEmpty)
        #expect(counted.entries == 0)
        #expect(counted.failure != nil)
        #expect(deletions.paths == [asset.standardizedFileURL])
    }
}
#endif
