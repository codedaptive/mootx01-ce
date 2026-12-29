import Foundation
import Testing
@testable import VaultKit

@Suite("VaultExportManifestDisk")
struct VaultExportManifestDiskTests {
    private let date = Date(timeIntervalSince1970: 1_700_000_000)

    private func root() throws -> URL {
        let url = FileManager.default.temporaryDirectory.appendingPathComponent("manifest-test-\(UUID())", isDirectory: true)
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        return url
    }

    private func expectAdapterError(_ operation: () throws -> Void) {
        do {
            try operation()
            Issue.record("Expected adapterError")
        } catch VaultKitError.adapterError {
        } catch {
            Issue.record("Expected adapterError, got \(error)")
        }
    }

    @Test func missingManifestIsNil() throws {
        let vault = try root()
        defer { try? FileManager.default.removeItem(at: vault) }
        #expect(try VaultExportManifest.read(vaultURL: vault) == nil)
    }

    @Test func mergeReadAndCanonicalBytes() throws {
        let vault = try root()
        defer { try? FileManager.default.removeItem(at: vault) }
        let merged = try VaultExportManifest.merge(["note.md": .init(sha256: "abc", drawerID: "row")], stampedAt: date, vaultURL: vault)
        let read = try #require(try VaultExportManifest.read(vaultURL: vault))
        let expected = #"{"exportedAt":"2023-11-14T22:13:20Z","files":{"note.md":{"drawerID":"row","sha256":"abc"}},"noteCount":1,"version":2}"#
        #expect(read == merged)
        #expect(try Data(contentsOf: vault.appendingPathComponent(".moot/export-manifest.json")) == Data(expected.utf8))
        #expect(read.encoded() == Data(expected.utf8))
    }

    @Test func concurrentMergesLoseNoStamps() async throws {
        let vault = try root()
        defer { try? FileManager.default.removeItem(at: vault) }
        try await withThrowingTaskGroup(of: Void.self) { group in
            for worker in 0..<2 {
                group.addTask {
                    for index in 0..<20 {
                        let path = "\(worker)-\(index).md"
                        try VaultExportManifest.merge([path: .init(sha256: path, drawerID: nil)], stampedAt: date, vaultURL: vault)
                    }
                }
            }
            try await group.waitForAll()
        }
        let result = try #require(try VaultExportManifest.read(vaultURL: vault))
        #expect(result.noteCount == 40)
        #expect(result.files.count == 40)
        for worker in 0..<2 {
            for index in 0..<20 {
                let path = "\(worker)-\(index).md"
                #expect(result.files[path]?.sha256 == path)
            }
        }
    }

    @Test func outsideMootSymlinkIsRefused() throws {
        let vault = try root()
        let outside = try root()
        defer {
            try? FileManager.default.removeItem(at: vault)
            try? FileManager.default.removeItem(at: outside)
        }
        try FileManager.default.createSymbolicLink(at: vault.appendingPathComponent(".moot"), withDestinationURL: outside)
        expectAdapterError {
            try VaultExportManifest.merge(["x.md": .init(sha256: "x", drawerID: nil)], stampedAt: date, vaultURL: vault)
        }
        #expect(try FileManager.default.contentsOfDirectory(atPath: outside.path).isEmpty)
    }

    @Test(arguments: [false, true]) func manifestSymlinkIsRefused(broken: Bool) throws {
        let vault = try root()
        let outside = try root()
        defer {
            try? FileManager.default.removeItem(at: vault)
            try? FileManager.default.removeItem(at: outside)
        }
        let dir = vault.appendingPathComponent(".moot", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let target = outside.appendingPathComponent("target.json")
        if !broken { try Data("original".utf8).write(to: target) }
        try FileManager.default.createSymbolicLink(at: dir.appendingPathComponent("export-manifest.json"), withDestinationURL: target)
        expectAdapterError {
            try VaultExportManifest.merge(["x.md": .init(sha256: "x", drawerID: nil)], stampedAt: date, vaultURL: vault)
        }
        if broken {
            #expect(!FileManager.default.fileExists(atPath: target.path))
        } else {
            #expect(try Data(contentsOf: target) == Data("original".utf8))
        }
    }

    @Test(arguments: ["not json", #"{"version":3,"exportedAt":"future","noteCount":0,"files":{}}"#])
    func invalidOrFutureManifestPreserved(input: String) throws {
        let vault = try root()
        defer { try? FileManager.default.removeItem(at: vault) }
        let dir = vault.appendingPathComponent(".moot", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let path = dir.appendingPathComponent("export-manifest.json")
        try Data(input.utf8).write(to: path)
        expectAdapterError {
            try VaultExportManifest.merge(["x.md": .init(sha256: "x", drawerID: nil)], stampedAt: date, vaultURL: vault)
        }
        #expect(try Data(contentsOf: path) == Data(input.utf8))
    }
}
