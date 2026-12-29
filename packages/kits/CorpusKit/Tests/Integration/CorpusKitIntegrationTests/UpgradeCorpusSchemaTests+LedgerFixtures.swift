import CorpusKitSchemaMigrations
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSchemaMigrations
import SQLite3
import SubstrateTypes
import SynapseKit
import Testing
@testable import CorpusKit
@testable import PersistenceKitSQLite

let testNow = Date(timeIntervalSince1970: 1_756_000_000)

func seedLedger(_ storage: any Storage, kitID: String, version: Int) async throws {
    try await storage.migrate(to: SchemaDeclaration(kitID: kitID, version: version, tables: []))
}

func version(_ storage: any Storage, _ kitID: String) async throws -> Int {
    try await storage.currentSchemaVersion(for: kitID)
}

func vectorState(_ storage: any Storage) async throws -> (rows: Int, generation: Int64) {
    let vectors = try await storage.rowStore.query(table: "vectors")
    var generation: Int64 = -1
    if case let .int(value)? = vectors.first?["generation"] { generation = value }
    return (vectors.count, generation)
}

func legacySQLiteEstate() async throws -> (storage: SQLiteStorage, dir: URL) {
    let dir = TestScratch.directory
        .appendingPathComponent("corpuskit-ledger-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    let storage = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5.0)))

    let current = VectorStore.schemaDeclaration
    let legacy = SchemaDeclaration(
        kitID: VectorStore.formerKitIDs[0],
        version: current.version,
        tables: current.tables,
        indices: current.indices,
        migrations: current.migrations)
    try await storage.migrate(to: legacy)
    _ = try await storage.rowStore.insert(table: "vectors", values: [
        "id": .uuid(UUID()),
        "item_id": .text("item-1"),
        "vector_index": .int(0),
        "model_id": .text("model-1"),
        "model_version": .text("1"),
        "kind": .int(0),
        "dim": .int(256),
        "payload": .blob(Data(repeating: 0xA5, count: 32)),
        "scale": .null,
        "filed_at": .timestamp(testNow),
        "ext": .null,
        "generation": .int(3),
    ])
    let claims = VectorRepresentationClaims.schemaDeclaration
    try await storage.migrate(to: SchemaDeclaration(
        kitID: VectorRepresentationClaims.formerKitIDs[0],
        version: claims.version,
        tables: claims.tables,
        indices: claims.indices,
        migrations: claims.migrations))
    return (storage, dir)
}

func conflictedSQLiteEstate() async throws -> (storage: SQLiteStorage, dir: URL) {
    let (storage, dir) = try await legacySQLiteEstate()
    try await seedLedger(storage, kitID: VectorStore.kitID, version: VectorStore.schemaDeclaration.version)
    try await seedLedger(
        storage, kitID: VectorRepresentationClaims.kitID,
        version: VectorRepresentationClaims.schemaDeclaration.version)
    return (storage, dir)
}
