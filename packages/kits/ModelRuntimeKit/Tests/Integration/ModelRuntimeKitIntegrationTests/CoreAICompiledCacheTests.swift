#if canImport(Darwin)
import Foundation
import ModelRuntimeKit
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKitProviders

@Suite("Core AI compiled cache")
struct CoreAICompiledCacheTests {
    struct ClearRow: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let bundleIdentifier: String?
        let keyEntry: Bool
        let deleteFails: Bool
        let deleted: [String]
        let currentRemoved: [[String]]
        let sweepRemoved: [[String]]?
    }

    @Test("clear(package:) deletes entries in the selected folder, then sweeps the product and selected folders",
          arguments: [
              ClearRow(testDescription: "bundle id: in place, deleted and swept", bundleIdentifier: "com.apple.dt.xctest.tool",
                       keyEntry: true, deleteFails: false, deleted: ["selector.aimodel"],
                       currentRemoved: [["com.apple.dt.xctest.tool", CompiledCacheFixture.hex]],
                       sweepRemoved: [["mootai", CompiledCacheFixture.hex], ["com.apple.dt.xctest.tool", CompiledCacheFixture.hex]]),
              ClearRow(testDescription: "bundle id: the process folder is not in place", bundleIdentifier: "com.apple.dt.xctest.tool",
                       keyEntry: false, deleteFails: false, deleted: [], currentRemoved: [["mootai", CompiledCacheFixture.hex]],
                       sweepRemoved: [["mootai", CompiledCacheFixture.hex], ["com.apple.dt.xctest.tool", CompiledCacheFixture.hex]]),
              ClearRow(testDescription: "no bundle id: process entry is in place", bundleIdentifier: nil,
                       keyEntry: true, deleteFails: false, deleted: ["selector.aimodel"],
                       currentRemoved: [["mootai", CompiledCacheFixture.hex]], sweepRemoved: [["mootai", CompiledCacheFixture.hex]]),
              ClearRow(testDescription: "no bundle id: another folder is not in place", bundleIdentifier: nil,
                       keyEntry: false, deleteFails: false, deleted: [], currentRemoved: [],
                       sweepRemoved: [["mootai", CompiledCacheFixture.hex]]),
              ClearRow(testDescription: "a delete that throws refuses the clear", bundleIdentifier: "com.apple.dt.xctest.tool",
                       keyEntry: true, deleteFails: true, deleted: ["selector.aimodel"], currentRemoved: [], sweepRemoved: nil),
          ])
    func clearPackage(_ row: ClearRow) throws {
        let fm = FileManager.default
        let seeded = try CompiledCacheFixture.seed()
        defer { try? fm.removeItem(at: seeded.root) }
        let os = CoreAICompiledCache.currentOSVersion
        let sweepOS = os == "25A1" ? "25B7" : "25A1"
        let folder = CoreAICompiledCache.cacheFolderName(bundleIdentifier: row.bundleIdentifier, processName: "mootai")
        let mootai = try CompiledCacheFixture.makeEntry(seeded.cache, "\(sweepOS)/mootai/\(CompiledCacheFixture.hex)")
        let other = try CompiledCacheFixture.makeEntry(seeded.cache, "\(os)/other-program/\(CompiledCacheFixture.hex)")
        if row.bundleIdentifier != nil { _ = try CompiledCacheFixture.makeEntry(seeded.cache, "\(sweepOS)/com.apple.dt.xctest.tool/\(CompiledCacheFixture.hex)") }
        if row.keyEntry {
            _ = try CompiledCacheFixture.makeEntry(seeded.cache, "\(os)/\(folder)/\(CompiledCacheFixture.hex)")
        } else if row.bundleIdentifier != nil {
            _ = try CompiledCacheFixture.makeEntry(seeded.cache, "\(os)/mootai/\(CompiledCacheFixture.hex)")
        }
        let deletions = Deletions(fails: row.deleteFails)

        let removed = Result {
            try CoreAICompiledCache.clear(package: seeded.package, root: seeded.cache, processNames: ["mootai"],
                                          folderName: folder, deleting: deletions.delete)
        }

        #expect(deletions.paths.map(\.lastPathComponent) == row.deleted)
        if let expected = row.sweepRemoved {
            let paths = try removed.get().map { Array($0.pathComponents.suffix(3)) }
            #expect(paths.filter { $0[0] == os }.map { Array($0.suffix(2)) } == row.currentRemoved)
            #expect(paths.filter { $0[0] == sweepOS }.map { Array($0.suffix(2)) } == expected)
            #expect(paths.count == row.currentRemoved.count + expected.count)
            #expect(!fm.fileExists(atPath: mootai.path))
        } else {
            #expect(throws: CoreAICompiledCache.ClearError.self) { try removed.get() }
            #expect(fm.fileExists(atPath: mootai.path))
        }
        #expect(fm.fileExists(atPath: other.path))
    }

    @Test("clear retains removed entries when a later removal fails")
    func clearEntryNamesPartialRemoval() throws {
        let fm = FileManager.default
        let seeded = try CompiledCacheFixture.seed()
        defer { try? fm.removeItem(at: seeded.root) }
        let first = try CompiledCacheFixture.makeEntry(seeded.cache, "25A1/mootai/\(CompiledCacheFixture.hex)")
        let second = try CompiledCacheFixture.makeEntry(seeded.cache, "25B7/mootai/\(CompiledCacheFixture.hex)")
        let locked = second.deletingLastPathComponent()
        try fm.setAttributes([.posixPermissions: 0o555], ofItemAtPath: locked.path)
        defer { try? fm.setAttributes([.posixPermissions: 0o755], ofItemAtPath: locked.path) }
        var removed: [URL] = []
        let result = Result {
            try CoreAICompiledCache.clear(entryNames: [CompiledCacheFixture.hex], root: seeded.cache,
                                          processNames: ["mootai"], removed: &removed)
        }
        #expect(throws: (any Error).self) { try result.get() }
        if case .failure(let error) = result { #expect(!(error is CoreAICompiledCache.ClearError)) }
        #expect(removed.map { Array($0.pathComponents.suffix(3)) } == [Array(first.pathComponents.suffix(3))])
        #expect(!fm.fileExists(atPath: first.path))
        #expect(fm.fileExists(atPath: second.path))
    }

    @Test("purge counts only fully removed assets after a partial clear")
    func purgeCountedPartialRemoval() throws {
        let fm = FileManager.default
        let seeded = try CompiledCacheFixture.seed()
        defer { try? fm.removeItem(at: seeded.root) }
        let secondAsset = seeded.package.appendingPathComponent("other/other.aimodel")
        try fm.createDirectory(at: secondAsset, withIntermediateDirectories: true)
        try Data(repeating: 0xff, count: 32).write(to: secondAsset.appendingPathComponent("main.hash"))
        let secondHex = "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"
        _ = try CompiledCacheFixture.makeEntry(seeded.cache, "25A1/mootai/\(CompiledCacheFixture.hex)")
        _ = try CompiledCacheFixture.makeEntry(seeded.cache, "25A1/mootai/\(secondHex)")
        let remaining = try CompiledCacheFixture.makeEntry(seeded.cache, "25B7/mootai/\(secondHex)")
        let locked = remaining.deletingLastPathComponent()
        try fm.setAttributes([.posixPermissions: 0o555], ofItemAtPath: locked.path)
        defer { try? fm.setAttributes([.posixPermissions: 0o755], ofItemAtPath: locked.path) }
        var deleted: [URL] = []
        let counted = try CoreAICompiledCache.purgeCounted(package: seeded.package, root: seeded.cache,
                                                           folderName: "mootai") { deleted.append($0) }
        #expect(counted.entries == 2)
        #expect(counted.assets.map(\.standardizedFileURL) == [seeded.asset.standardizedFileURL])
        #expect(counted.failure != nil)
        #expect(deleted.isEmpty)
        #expect(fm.fileExists(atPath: remaining.path))
    }

    struct EntryRow: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let hashBytes: Int?
        let seeded: String?
        let linked: Bool
        let reads: Bool?
        let readerCalls: Int
        let expected: ModelCompiledEntry
        var rootContents: Data? = nil
        var bundleIdentifier: String? = nil
        var processName: String = "mootai"
    }

    private struct ReaderFailed: Error {}

    @Test("an asset's entry is the exact directory <root>/<os version>/<folder>/<hex of main.hash>, read by the unit's load",
          arguments: [
        EntryRow(testDescription: "no bundle id: the process folder is in place", hashBytes: 32, seeded: "25A1/mootai/" + CompiledCacheFixture.hex,
                 linked: false, reads: true, readerCalls: 1, expected: .inPlace),
        EntryRow(testDescription: "bundle id: the bundle folder is in place", hashBytes: 32,
                 seeded: "25A1/com.apple.dt.xctest.tool/" + CompiledCacheFixture.hex, linked: false, reads: true, readerCalls: 1,
                 expected: .inPlace, bundleIdentifier: "com.apple.dt.xctest.tool"),
        EntryRow(testDescription: "bundle id: the process folder alone is missing", hashBytes: 32,
                 seeded: "25A1/mootai/" + CompiledCacheFixture.hex, linked: false, reads: true, readerCalls: 0,
                 expected: .missing, bundleIdentifier: "com.apple.dt.xctest.tool"),
        EntryRow(testDescription: "present dir, another unit's entry", hashBytes: 32, seeded: "25A1/mootai/" + CompiledCacheFixture.hex,
                 linked: false, reads: false, readerCalls: 1, expected: .missing),
        EntryRow(testDescription: "present dir, the reader throws", hashBytes: 32, seeded: "25A1/mootai/" + CompiledCacheFixture.hex,
                 linked: false, reads: nil, readerCalls: 1, expected: .missing),
        EntryRow(testDescription: "missing", hashBytes: 32, seeded: nil, linked: false, reads: true, readerCalls: 0,
                 expected: .missing),
        EntryRow(testDescription: "symlinked dir", hashBytes: 32, seeded: "25A1/mootai/" + CompiledCacheFixture.hex, linked: true, reads: true,
                 readerCalls: 0, expected: .missing),
        EntryRow(testDescription: "no main.hash", hashBytes: nil, seeded: nil, linked: false, reads: true, readerCalls: 0,
                 expected: .unreadable),
        EntryRow(testDescription: "entry path cannot be looked up", hashBytes: 32, seeded: nil, linked: false, reads: true,
                 readerCalls: 0, expected: .unreadable, rootContents: Data()),
        EntryRow(testDescription: "31-byte main.hash", hashBytes: 31, seeded: nil, linked: false, reads: true,
                 readerCalls: 0, expected: .unreadable),
        EntryRow(testDescription: "33-byte main.hash", hashBytes: 33, seeded: nil, linked: false, reads: true,
                 readerCalls: 0, expected: .unreadable),
        EntryRow(testDescription: "other OS version dir", hashBytes: 32, seeded: "25B7/mootai/" + CompiledCacheFixture.hex, linked: false,
                 reads: true, readerCalls: 0, expected: .missing),
        EntryRow(testDescription: "other process", hashBytes: 32, seeded: "25A1/mootx01/" + CompiledCacheFixture.hex, linked: false,
                 reads: true, readerCalls: 0, expected: .missing),
    ])
    func entry(_ row: EntryRow) throws {
        let seeded = try CompiledCacheFixture.seed(hashBytes: row.hashBytes)
        defer { try? FileManager.default.removeItem(at: seeded.root) }
        if let contents = row.rootContents { try contents.write(to: seeded.cache) }
        if let relative = row.seeded, row.linked {
            let target = try CompiledCacheFixture.makeEntry(seeded.root, "elsewhere")
            _ = try CompiledCacheFixture.makeEntry(seeded.cache, (relative as NSString).deletingLastPathComponent)
            try FileManager.default.createSymbolicLink(at: seeded.cache.appendingPathComponent(relative), withDestinationURL: target)
        } else if let relative = row.seeded {
            _ = try CompiledCacheFixture.makeEntry(seeded.cache, relative)
        }
        var read: [URL] = []
        let entry = CoreAICompiledCache.entry(asset: seeded.asset, root: seeded.cache, osVersion: "25A1",
            folderName: CoreAICompiledCache.cacheFolderName(bundleIdentifier: row.bundleIdentifier,
                                                           processName: row.processName)) { asset in
            read.append(asset)
            guard let reads = row.reads else { throw ReaderFailed() }
            return reads
        }
        #expect(entry == row.expected)
        #expect(read == Array(repeating: seeded.asset, count: row.readerCalls))
    }

    @Test("entry names are the hex of each 32-byte main.hash under the package")
    func entryNames() throws {
        let seeded = try CompiledCacheFixture.seed()
        defer { try? FileManager.default.removeItem(at: seeded.root) }
        let short = seeded.package.appendingPathComponent("other/short.aimodel")
        try FileManager.default.createDirectory(at: short, withIntermediateDirectories: true)
        try Data(count: 31).write(to: short.appendingPathComponent("main.hash"))
        #expect(try CoreAICompiledCache.entryNames(inPackage: seeded.package) == [CompiledCacheFixture.hex])
    }

    struct DescriptorRow: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let listed: [String]
        let names: [String]?
    }

    @Test("descriptor entry names are the hex of each listed <x>.aimodel/main.hash, deduplicated and sorted", arguments: [
        DescriptorRow(testDescription: "two assets with one hash: one name",
                      listed: ["member/selector.aimodel/main.hash", "copy/twin.aimodel/main.hash"], names: [CompiledCacheFixture.hex]),
        DescriptorRow(testDescription: "not a main.hash, or not inside .aimodel: ignored",
                      listed: ["member/selector.aimodel/weights.bin", "plain/main.hash"], names: []),
        DescriptorRow(testDescription: "a wrong-size hash: nothing", listed: ["short/short.aimodel/main.hash"], names: []),
        DescriptorRow(testDescription: "a listed main.hash that does not exist: throws",
                      listed: ["gone/gone.aimodel/main.hash"], names: nil),
    ])
    func entryNamesOfDescriptor(_ row: DescriptorRow) throws {
        let fm = FileManager.default
        let seeded = try CompiledCacheFixture.seed()
        defer { try? fm.removeItem(at: seeded.root) }
        let files = ["copy/twin.aimodel/main.hash": 32, "plain/main.hash": 32, "member/selector.aimodel/weights.bin": 32,
                     "short/short.aimodel/main.hash": 31]
        for (relative, count) in files {
            let file = seeded.package.appendingPathComponent(relative)
            try fm.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
            try Data((0..<count).map { UInt8($0) }).write(to: file)
        }
        let descriptor = ModelPackageDescriptor(
            packageID: "p", checkpointRevision: "r",
            assets: row.listed.map { ModelAsset(name: $0, path: seeded.package.appendingPathComponent($0).path, sha256: "", bytes: 0) },
            tokenizerHash: "", architecture: "", precision: "", backendABI: "", adapterVersion: "",
            supportedTaskKinds: [], languages: [], inputLimit: 0, outputLimit: 0, installedBytes: 0, estimatedPeakBytes: 0)
        if let names = row.names {
            #expect(try CoreAICompiledCache.entryNames(descriptor: descriptor) == names)
        } else {
            #expect(throws: CoreAICompiledCache.ClearError.self) { try CoreAICompiledCache.entryNames(descriptor: descriptor) }
        }
    }
}
#endif
