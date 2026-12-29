import CorpusKit
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import SubstrateTypes
import Testing

@Suite(.scratchDirectory)
struct CorpusUpgradeTests {
    @Test func corpusV3StoreConvertsThroughUpgrade() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let url = TestScratch.directory.appendingPathComponent("corpus-\(UUID()).sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5)))
        let owner = OwnerCredentials(ownerIdentifier: "corpus-upgrade")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        try await EstateFormatStore(storage: storage).stamp(.v1_18, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        let chunkColumns: [ColumnDeclaration] = [
            .uuid("id"), .text("source_id"), .int("start_offset"), .int("length"), .text("text"), .hlc("hlc"),
            .json("metadata"), .timestamp("created_at"), .json("ext", nullable: true),
            .blob("content_hash", nullable: true),
        ]
        let metadataColumns: [ColumnDeclaration] = [.text("source_id"), .blob("merkle_root", nullable: true)]
        let tables: [TableDeclaration] = [
            TableDeclaration(name: "chunks", columns: chunkColumns, primaryKey: ["id"], hashable: true),
            TableDeclaration(name: "corpus_metadata", columns: metadataColumns, primaryKey: ["source_id"]),
        ]
        let indices: [IndexDeclaration] = [
            IndexDeclaration(name: "idx_chunks_source", table: "chunks", columns: ["source_id"]),
            IndexDeclaration(name: "idx_chunks_hlc", table: "chunks", columns: ["hlc"]),
        ]
        try await storage.migrate(to: SchemaDeclaration(
            kitID: "CorpusKit", version: 3, tables: tables, indices: indices))
        let chunkID: UUID = Chunk.deriveID(sourceID: "legacy", startOffset: 0, text: "legacy text")
        let stamp = HLC(physicalTime: 1, logicalCount: 0, nodeID: 1)
        let chunk: [String: TypedValue] = [
            "id": .uuid(chunkID), "source_id": .text("legacy"), "start_offset": .int(0), "length": .int(11),
            "text": .text("legacy text"), "hlc": .hlc(stamp), "metadata": .json(Data("{}".utf8)),
            "created_at": .timestamp(now), "ext": .null, "content_hash": .blob(Data(repeating: 0xA0, count: 32)),
        ]
        _ = try await storage.rowStore.insert(table: "chunks", values: chunk)
        #expect(try await storage.currentSchemaVersion(for: "CorpusKit") == 3)
        let token = mintSchemaUpgradeAdmission()
        let admitted = try await GLKMigrationCatalog.upgradeStorage(storage, admission: token)
        _ = try await GLKMigrationCatalog.continueUpgrade(admitted, kit: kit, handle: handle,
                                                           admission: token, queue: makeInMemoryQueue(), now: now)
        #expect(try await storage.currentSchemaVersion(for: "CorpusKit") == 5)
        let corpus = try await Corpus(storage: storage, models: [.deterministic])
        #expect(try await corpus.count() == 1)
        try await kit.close(handle)
    }
}
