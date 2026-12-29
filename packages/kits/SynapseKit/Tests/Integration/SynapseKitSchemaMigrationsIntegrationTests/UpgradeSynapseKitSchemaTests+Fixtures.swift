import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SynapseKit
import Testing

let generationIndex = "idx_vectors_item_model_kind_generation"

struct UpgradeEstate {
    let url: URL
    let configuration: EstateConfiguration

    init() throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        url = directory.appendingPathComponent("estate.sqlite")
        configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5))
    }

    func remove() {
        try? FileManager.default.removeItem(at: url.deletingLastPathComponent())
    }

    func seed(kitID: String, version: Int) async throws -> SQLiteStorage {
        let storage = try SQLiteStorage(configuration: configuration)
        let vectors = VectorStore.schemaDeclaration
        let claims = VectorRepresentationClaims.schemaDeclaration
        try await storage.open(schema: SchemaDeclaration(
            kitID: kitID, version: version, tables: vectors.tables,
            indices: vectors.indices.filter { version == 7 || $0.name != generationIndex },
            migrations: vectors.migrations.filter { $0.toVersion <= version }))
        try await storage.open(schema: SchemaDeclaration(
            kitID: kitID + "Claims", version: 1, tables: claims.tables,
            indices: claims.indices, migrations: claims.migrations))
        _ = try await storage.rowStore.insert(table: "vectors", values: [
            "id": .uuid(UUID()), "item_id": .text("item-1"), "vector_index": .int(0),
            "model_id": .text("model-1"), "model_version": .text("1"), "kind": .int(0),
            "dim": .int(256), "payload": .blob(Data(repeating: 0xA5, count: 32)),
            "scale": .null, "filed_at": .timestamp(Date(timeIntervalSince1970: 1_756_000_000)),
            "ext": .null, "generation": .int(3),
        ])
        return storage
    }
}

func ledger(_ storage: SQLiteStorage) async throws -> [String: Int] {
    var versions: [String: Int] = [:]
    for id in ["SynapseKit", "VectorKit", "SynapseKitClaims", "VectorKitClaims"] {
        versions[id] = try await storage.currentSchemaVersion(for: id)
    }
    return versions
}

func hasGenerationIndex(_ storage: SQLiteStorage) async throws -> Bool {
    let catalog = try await storage.rowStore.query(table: "sqlite_master")
    return catalog.contains { $0["type"] == .text("index") && $0["name"] == .text(generationIndex) }
}

func expectGenerationThree(_ storage: SQLiteStorage) async throws {
    let rows = try await storage.rowStore.query(table: "vectors")
    #expect(rows.count == 1)
    #expect(rows.first?["generation"] == .int(3))
}

func expectFrozenRefusal(seedKitID: String, storedVersion: Int) async throws {
    let estate = try UpgradeEstate()
    defer { estate.remove() }
    let seed = try await estate.seed(kitID: seedKitID, version: 6)
    await seed.close()
    let before = try Data(contentsOf: estate.url)
    let storage = try SQLiteStorage(configuration: estate.configuration)
    let refusal = StorageError.frozenSchemaRequiresMigration(
        kitID: "SynapseKit", storedVersion: storedVersion, declaredVersion: 7)
    await #expect(throws: refusal) {
        try await storage.open(schema: VectorStore.schemaDeclaration)
    }
    await storage.close()
    #expect(try Data(contentsOf: estate.url) == before)
}
