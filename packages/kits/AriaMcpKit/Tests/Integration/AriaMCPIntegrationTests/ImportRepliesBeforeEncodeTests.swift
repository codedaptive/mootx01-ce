import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SQLite3
import Testing
import VaultKit
@testable import AriaMCP

@Suite(.scratchDirectory)
struct ImportRepliesBeforeEncodeTests {
    private let now = Date(timeIntervalSince1970: 1_700_000_000)

    private func wiredEstate() async throws -> (GeniusLocusKit, EstateHandle, ToolDispatcher) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        guard case .new(let token) = state else {
            throw CocoaError(.coderInvalidValue)
        }
        let owner = OwnerCredentials(ownerIdentifier: "import-replies-before-encode")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: token, now: now)
        try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: now)
        return (kit, handle, ToolDispatcher(kit: kit, handle: handle))
    }

    @Test(.timeLimit(.minutes(1)))
    func palaceImportRepliesBeforeEncode() async throws {
        let root = ScratchDirectory.active.appendingPathComponent("palace-fixture", isDirectory: true)
        let palace = root.appendingPathComponent("palace", isDirectory: true)
        try FileManager.default.createDirectory(at: palace, withIntermediateDirectories: true)
        var db: OpaquePointer?
        let openResult = sqlite3_open(palace.appendingPathComponent("chroma.sqlite3").path, &db)
        defer { sqlite3_close(db) }
        try #require(openResult == SQLITE_OK)
        let sql = """
            CREATE TABLE collections (id TEXT, name TEXT);
            CREATE TABLE segments (id TEXT, scope TEXT, collection TEXT);
            CREATE TABLE embeddings (id INTEGER, segment_id TEXT, embedding_id TEXT);
            CREATE TABLE embedding_metadata (id INTEGER, key TEXT, string_value TEXT,
                                             int_value INTEGER, float_value REAL, bool_value INTEGER);
            INSERT INTO collections VALUES ('c', 'mempalace_drawers');
            INSERT INTO segments VALUES ('s', 'METADATA', 'c');
            INSERT INTO embeddings VALUES (1, 's', 'drawer-one');
            INSERT INTO embedding_metadata (id, key, string_value)
                VALUES (1, 'chroma:document', 'A note imported from the palace.');
            """
        try #require(sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK)
        let (kit, handle, dispatcher) = try await wiredEstate()
        kit.foregroundGate.enter()
        defer { kit.foregroundGate.leave(); Task { try? await kit.close(handle) } }

        let result = try await dispatcher.dispatch(
            name: "moot_palace_import", arguments: .object(["palace_path": .string(root.path)]))
        #expect(result.objectValue?["isError"] == .bool(false))
        let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(data["drawers_written"] == .integer(1))
        #expect(data["enqueued_for_encode"] == .integer(1))
        let statuses = try await kit.drainStatuses(handle, now: now)
        let encode = try #require(statuses.first { $0.name == DrainStatus.corpusEncodeName })
        #expect(encode.pending == 1)
        #expect(encode.inFlight == 0)
        #expect(encode.detail == "encoded_chunks: 0")
    }

    @Test(.timeLimit(.minutes(1)))
    func reconcileApplyRepliesBeforeEncode() async throws {
        let root = ScratchDirectory.active.appendingPathComponent("vault-fixture", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        try "# Added note\n\nA new note for reconcile.\n".write(
            to: root.appendingPathComponent("Added.md"), atomically: true, encoding: .utf8)
        try VaultExportManifest.merge([:], stampedAt: now, vaultURL: root)
        let (kit, handle, dispatcher) = try await wiredEstate()
        kit.foregroundGate.enter()
        defer { kit.foregroundGate.leave(); Task { try? await kit.close(handle) } }

        let result = try await dispatcher.dispatch(name: "moot_vault_reconcile", arguments: .object([
            "vaultPath": .string(root.path), "apply": .bool(true),
        ]))
        #expect(result.objectValue?["isError"] == .bool(false))
        let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(data["added"] == .array([.string("Added.md")]))
        let report = try #require(data["import_report"]?.objectValue)
        #expect(report["drawers_written"] == .integer(1))
        let statuses = try await kit.drainStatuses(handle, now: now)
        let encode = try #require(statuses.first { $0.name == DrainStatus.corpusEncodeName })
        #expect(encode.pending == 1)
        #expect(encode.inFlight == 0)
        #expect(encode.detail == "encoded_chunks: 0")
    }
}
