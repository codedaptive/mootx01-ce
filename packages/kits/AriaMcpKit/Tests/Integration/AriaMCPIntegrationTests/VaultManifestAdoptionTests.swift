import CryptoKit
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
import Testing
@testable import AriaMCP

@Suite("Vault manifest adoption", .serialized, .scratchDirectory)
struct VaultManifestAdoptionTests {
    private func openEstate(_ kit: GeniusLocusKit) async throws -> EstateHandle {
        let owner = OwnerCredentials(ownerIdentifier: "manifest-adoption")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
        return try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000))
    }

    private func vault() throws -> URL {
        let root = ScratchDirectory.active.appendingPathComponent("manifest-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: root.appendingPathComponent(".moot"), withIntermediateDirectories: true)
        return root
    }

    private func seed(_ json: String, at vault: URL) throws -> URL {
        let path = vault.appendingPathComponent(".moot/export-manifest.json")
        try Data(json.utf8).write(to: path)
        return path
    }

    /// Every regular file under `root`, keyed by its root-relative path. Both sides are
    /// resolved through symlinks first: the enumerator reports the scratch directory
    /// under `/private/var` while `root` may spell it `/var`.
    private func vaultFileHashes(_ root: URL) throws -> [String: String] {
        let rootComponents = root.resolvingSymlinksInPath().standardizedFileURL.pathComponents
        let enumerator = try #require(FileManager.default.enumerator(
            at: root, includingPropertiesForKeys: [.isRegularFileKey]))
        var hashes: [String: String] = [:]
        for case let url as URL in enumerator {
            guard try url.resourceValues(forKeys: [.isRegularFileKey]).isRegularFile == true else { continue }
            let components = url.resolvingSymlinksInPath().standardizedFileURL.pathComponents
            try #require(components.starts(with: rootComponents))
            let path = components.dropFirst(rootComponents.count).joined(separator: "/")
            hashes[path] = SHA256.hash(data: try Data(contentsOf: url))
                .map { String(format: "%02x", $0) }.joined()
        }
        return hashes
    }

    private func export(_ dispatcher: ToolDispatcher, vault: URL) async throws -> [String: JSONValue] {
        let launched = try await dispatcher.dispatch(name: "moot_vault_export", arguments: .object([
            "vaultPath": .string(vault.path), "scope": .string("believed")]))
        let id = try #require(launched.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["job_id"]?.stringValue)
        for _ in 0..<500 {
            let result = try await dispatcher.dispatch(name: "moot_vault_job", arguments: .object(["job_id": .string(id)]))
            let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
            if data["status"] != .string("running") { return data }
            try await Task.sleep(for: .milliseconds(10))
        }
        throw CancellationError()
    }

    @Test func exportLeavesLegacyManifestUnchanged() async throws {
        let root = try vault()
        defer { try? FileManager.default.removeItem(at: root) }
        let path = try seed(#"{"exportedAt":"2026-01-01T00:00:00Z","noteCount":1,"files":{"other.md":{"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}}}"#, at: root)
        let original = try Data(contentsOf: path)
        let kit = GeniusLocusKit()
        let handle = try await openEstate(kit)
        _ = try await kit.capture(handle, CaptureFrame(content: "Manifest export note", channel: .typed,
            room: "manifest", latticeAnchor: .udc("004"), addedBy: "test", embeddingModelID: "test-model-v1"),
            now: Date(timeIntervalSince1970: 1_700_000_000))
        let result = try await export(ToolDispatcher(kit: kit, handle: handle), vault: root)
        #expect(result["status"] == .string("complete"))
        #expect(result["export"]?.objectValue?["note_count"] == .integer(1))
        #expect(result["export"]?.objectValue?["exported_at"] == .string("2026-01-01T00:00:00Z"))
        #expect(try vaultFileHashes(root).keys.contains { $0.hasSuffix(".md") })
        #expect(try Data(contentsOf: path) == original)
    }

    @Test func reconcileApplyLeavesLegacyManifestUnchanged() async throws {
        let root = try vault()
        defer { try? FileManager.default.removeItem(at: root) }
        let path = try seed(#"{"exportedAt":"2026-01-01T00:00:00Z","noteCount":1,"files":{"other.md":{"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}}}"#, at: root)
        try Data("# Imported\n\nimport me\n".utf8).write(to: root.appendingPathComponent("Imported.md"))
        let original = try Data(contentsOf: path)
        let kit = GeniusLocusKit()
        let handle = try await openEstate(kit)
        let result = try #require(try await VaultTools.reconcileSnapshot(
            kit: kit, handle: handle, vaultURL: root, apply: true, now: Date(timeIntervalSince1970: 0)))
        #expect(result.applied == true)
        #expect(result.manifestWasLegacy == true)
        #expect(result.restampedCount == nil)
        #expect(result.importReport != nil)
        #expect(result.importReport?.drawersWritten == 1)
        #expect(try Data(contentsOf: path) == original)
    }

    @Test func exportPreservesOtherWriterAndReplacesWrittenStamp() async throws {
        let root = try vault()
        defer { try? FileManager.default.removeItem(at: root) }
        let kit = GeniusLocusKit()
        let handle = try await openEstate(kit)
        _ = try await kit.capture(handle, CaptureFrame(content: "Manifest export note", channel: .typed,
            room: "manifest", latticeAnchor: .udc("004"), addedBy: "test", embeddingModelID: "test-model-v1"),
            now: Date(timeIntervalSince1970: 1_700_000_000))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let first = try await export(dispatcher, vault: root)
        try #require(first["status"] == .string("complete"))
        let before = try #require(try VaultTools.statusSnapshot(vaultURL: root).manifest)
        let writtenPath = try #require(before.files.keys.first)
        let quotedPath = String(decoding: try JSONEncoder().encode(writtenPath), as: UTF8.self)
        let json = #"{"version":2,"exportedAt":"1970-01-01T00:00:00Z","noteCount":2,"files":{"other.md":{"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","drawerID":"row-1"},"#
            + quotedPath + #":{"sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","drawerID":"old-row"}}}"#
        try seed(json, at: root)
        let result = try await export(dispatcher, vault: root)
        #expect(result["status"] == .string("complete"))
        #expect(result["export"]?.objectValue?["note_count"] == .integer(1))
        let manifest = try #require(try VaultTools.statusSnapshot(vaultURL: root).manifest)
        #expect(manifest.noteCount == 2)
        #expect(manifest.files["other.md"]?.sha256 == "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
        #expect(manifest.files["other.md"]?.drawerID == "row-1")
        #expect(manifest.files[writtenPath]?.drawerID == nil)
        let writtenHash = try #require(try VaultTools.hashAllNotes(vaultURL: root)[writtenPath])
        #expect(writtenHash.count == 64)
        #expect(manifest.files[writtenPath]?.sha256 == writtenHash)
        #expect(result["export"]?.objectValue?["exported_at"] == .string(manifest.exportedAt))
    }

    @Test func reconcileApplyPreservesOtherStampsAndReplacesImportedStamp() async throws {
        let root = try vault()
        defer { try? FileManager.default.removeItem(at: root) }
        let manifestURL = try seed(#"{"version":2,"exportedAt":"1970-01-01T00:00:00Z","noteCount":2,"files":{"other.md":{"sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","drawerID":"row-1"},"Imported.md":{"sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","drawerID":"old-row"}}}"#, at: root)
        try Data("hello".utf8).write(to: root.appendingPathComponent("Imported.md"))
        let original = try Data(contentsOf: manifestURL)
        let kit = GeniusLocusKit()
        let handle = try await openEstate(kit)
        let now = Date(timeIntervalSince1970: 0)
        let dry = try await VaultTools.reconcileSnapshot(kit: kit, handle: handle, vaultURL: root, apply: false, now: now)
        #expect(dry?.applied == false)
        #expect(try Data(contentsOf: manifestURL) == original)
        let applied = try await VaultTools.reconcileSnapshot(kit: kit, handle: handle, vaultURL: root, apply: true, now: now)
        #expect(applied?.applied == true)
        #expect(applied?.restampedCount == 1)
        let manifest = try #require(try VaultTools.statusSnapshot(vaultURL: root).manifest)
        #expect(manifest.noteCount == 2)
        #expect(manifest.exportedAt == "1970-01-01T00:00:00Z")
        #expect(manifest.files["other.md"]?.sha256 == "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
        #expect(manifest.files["other.md"]?.drawerID == "row-1")
        #expect(manifest.files["Imported.md"]?.sha256 == "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824")
        #expect(manifest.files["Imported.md"]?.drawerID == nil)
    }

    @Test func futureManifestIsReadableButApplyRefusesWithoutRewriting() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let root = try vault()
        defer { try? FileManager.default.removeItem(at: root) }
        let path = try seed(#"{"version":3,"exportedAt":"1970-01-01T00:00:00Z","noteCount":0,"files":{}}"#, at: root)
        try Data("hello".utf8).write(to: root.appendingPathComponent("Pending.md"))
        let original = try Data(contentsOf: path)
        let filesBefore = try vaultFileHashes(root)
        #expect(filesBefore.keys.sorted() == [".moot/export-manifest.json", "Pending.md"])
        #expect(filesBefore["Pending.md"] == "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824")
        let kit = GeniusLocusKit()
        let handle = try await openEstate(kit)
        let before = try await kit.recall(handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured), now: now)
        #expect(before.count == 0)
        let status = try VaultTools.statusSnapshot(vaultURL: root)
        #expect(status.manifest?.version == 3)
        #expect(status.manifest?.noteCount == 0)
        #expect(status.manifest?.exportedAt == "1970-01-01T00:00:00Z")
        #expect(try Data(contentsOf: path) == original)
        let dry = try #require(try await VaultTools.reconcileSnapshot(
            kit: kit, handle: handle, vaultURL: root, apply: false, now: Date(timeIntervalSince1970: 0)))
        #expect(dry.applied == false)
        #expect(dry.manifestWasLegacy == false)
        #expect(dry.added == ["Pending.md"])
        #expect(try Data(contentsOf: path) == original)
        do {
            _ = try await VaultTools.reconcileSnapshot(
                kit: kit, handle: handle, vaultURL: root, apply: true, now: Date(timeIntervalSince1970: 0))
            Issue.record("Expected a future manifest to refuse apply")
        } catch {
            #expect(String(describing: error).contains("newer than 2"))
        }
        let after = try await kit.recall(handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured), now: now)
        #expect(after.count == before.count)
        #expect(after.count == 0)
        #expect(try vaultFileHashes(root) == filesBefore)
        #expect(try Data(contentsOf: path) == original)
    }

    @Test func exportWithFutureManifestFailsBeforeWritingNotes() async throws {
        let root = try vault()
        defer { try? FileManager.default.removeItem(at: root) }
        let path = try seed(#"{"version":3,"exportedAt":"1970-01-01T00:00:00Z","noteCount":0,"files":{}}"#, at: root)
        let original = try Data(contentsOf: path)
        let filesBefore = try vaultFileHashes(root)
        #expect(filesBefore.keys.sorted() == [".moot/export-manifest.json"])
        let kit = GeniusLocusKit()
        let handle = try await openEstate(kit)
        _ = try await kit.capture(handle, CaptureFrame(content: "Future manifest export note", channel: .typed,
            room: "manifest", latticeAnchor: .udc("004"), addedBy: "test", embeddingModelID: "test-model-v1"),
            now: Date(timeIntervalSince1970: 1_700_000_000))
        let job = try await export(ToolDispatcher(kit: kit, handle: handle), vault: root)
        #expect(job["status"] == .string("failed"))
        #expect(job["error"] == .string("The requested data-mobility operation is unavailable in the selected estate."))
        #expect(try vaultFileHashes(root) == filesBefore)
        #expect(try Data(contentsOf: path) == original)
    }

    @Test func exportWithUndecodableManifestFailsBeforeWritingNotes() async throws {
        let root = try vault()
        defer { try? FileManager.default.removeItem(at: root) }
        let path = try seed("not json", at: root)
        let original = try Data(contentsOf: path)
        let filesBefore = try vaultFileHashes(root)
        #expect(filesBefore.keys.sorted() == [".moot/export-manifest.json"])
        let kit = GeniusLocusKit()
        let handle = try await openEstate(kit)
        _ = try await kit.capture(handle, CaptureFrame(content: "Undecodable manifest export note", channel: .typed,
            room: "manifest", latticeAnchor: .udc("004"), addedBy: "test", embeddingModelID: "test-model-v1"),
            now: Date(timeIntervalSince1970: 1_700_000_000))
        let job = try await export(ToolDispatcher(kit: kit, handle: handle), vault: root)
        #expect(job["status"] == .string("failed"))
        #expect(try vaultFileHashes(root) == filesBefore)
        #expect(try Data(contentsOf: path) == original)
    }

    @Test func stampsAndNoteHashesUseRawBytesIncludingBOM() throws {
        let root = try vault()
        defer { try? FileManager.default.removeItem(at: root) }
        try Data([0xef, 0xbb, 0xbf, 0x68, 0x65, 0x6c, 0x6c, 0x6f]).write(to: root.appendingPathComponent("bom.md"))
        try Data("hello".utf8).write(to: root.appendingPathComponent("plain.md"))
        let stamps = try VaultTools.exportStamps(vaultURL: root, writtenPaths: ["bom.md", "plain.md", "bom.md"])
        let hashes = try VaultTools.hashAllNotes(vaultURL: root)
        #expect(stamps.count == 2)
        #expect(stamps["bom.md"]?.sha256 == "7489ebbcc2a00056ddaaaac190bce473e5c03696ea1bd8ed83cf59a174283862")
        #expect(hashes["bom.md"] == "7489ebbcc2a00056ddaaaac190bce473e5c03696ea1bd8ed83cf59a174283862")
        #expect(stamps["plain.md"]?.sha256 == "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824")
        #expect(hashes["plain.md"] == "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824")
        #expect(stamps["bom.md"]?.drawerID == nil)
        #expect(stamps["plain.md"]?.drawerID == nil)
    }

    @Test func symlinkedManifestIsRefusedByStatusAndReconcile() async throws {
        let root = try vault()
        defer { try? FileManager.default.removeItem(at: root) }
        let target = root.appendingPathComponent("outside.json")
        let original = Data(#"{"version":2,"exportedAt":"1970-01-01T00:00:00Z","noteCount":0,"files":{}}"#.utf8)
        try original.write(to: target)
        try FileManager.default.createSymbolicLink(at: root.appendingPathComponent(".moot/export-manifest.json"), withDestinationURL: target)
        let kit = GeniusLocusKit()
        let handle = try await openEstate(kit)
        #expect(throws: (any Error).self) { try VaultTools.statusSnapshot(vaultURL: root) }
        await #expect(throws: (any Error).self) {
            try await VaultTools.reconcileSnapshot(kit: kit, handle: handle, vaultURL: root, apply: false, now: Date(timeIntervalSince1970: 0))
        }
        #expect(try Data(contentsOf: target) == original)
    }

    /// Apply must not write through a foreign .moot parent.
    @Test func reconcileApplyRefusesSymlinkedMootParentDir() async throws {
        let fm = FileManager.default
        let vault = ScratchDirectory.active.appendingPathComponent("vault-\(UUID().uuidString)")
        let foreign = ScratchDirectory.active.appendingPathComponent("foreign-\(UUID().uuidString)")
        try fm.createDirectory(at: vault, withIntermediateDirectories: true)
        try fm.createDirectory(at: foreign, withIntermediateDirectories: true)
        defer { try? fm.removeItem(at: vault); try? fm.removeItem(at: foreign) }
        let original = Data(#"{"version":2,"exportedAt":"1970-01-01T00:00:00Z","noteCount":0,"files":{}}"#.utf8)
        let foreignManifest = foreign.appendingPathComponent("export-manifest.json")
        try original.write(to: foreignManifest)
        try fm.createSymbolicLink(at: vault.appendingPathComponent(".moot"), withDestinationURL: foreign)
        let kit = GeniusLocusKit()
        let handle = try await openEstate(kit)
        await #expect(throws: (any Error).self) {
            try await VaultTools.reconcileSnapshot(kit: kit, handle: handle, vaultURL: vault, apply: true, now: Date(timeIntervalSince1970: 0))
        }
        #expect(try Data(contentsOf: foreignManifest) == original)
        #expect(try fm.contentsOfDirectory(atPath: foreign.path).sorted() == ["export-manifest.json"])
    }

    @Test func malformedManifestIsRefusedByStatusAndReconcile() async throws {
        let root = try vault()
        defer { try? FileManager.default.removeItem(at: root) }
        let path = try seed("{not-json", at: root)
        let kit = GeniusLocusKit()
        let handle = try await openEstate(kit)
        #expect(throws: (any Error).self) { try VaultTools.statusSnapshot(vaultURL: root) }
        await #expect(throws: (any Error).self) {
            try await VaultTools.reconcileSnapshot(kit: kit, handle: handle, vaultURL: root, apply: false, now: Date(timeIntervalSince1970: 0))
        }
        #expect(try Data(contentsOf: path) == Data("{not-json".utf8))
    }
}
