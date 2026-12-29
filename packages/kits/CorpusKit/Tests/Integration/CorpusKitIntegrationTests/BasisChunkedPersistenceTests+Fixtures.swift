// BasisChunkedPersistenceTests fixtures shared by the split files of the suite declared in BasisChunkedPersistenceTests.swift.

import Testing
import Foundation
import CorpusKit
import PersistenceKit
import PersistenceKitSQLite
import CorpusKitTestSupport

extension BasisChunkedPersistenceTests {
    // MARK: - Helpers
    func scratchURL() -> URL {
        TestScratch.directory
            .appendingPathComponent("corpuskit-chunks-\(UUID().uuidString).sqlite3")
    }

    func scratch() throws -> any Storage {
        try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: scratchURL(), busyTimeout: 5.0)))
    }

    func store(_ storage: any Storage) -> BasisStore {
        BasisStore(storage: storage, chunkByteLimit: testChunkLimit)
    }

    func migrateAndStore(_ storage: any Storage) async throws -> BasisStore {
        try await storage.migrate(to: BasisStore.schemaDeclaration)
        return store(storage)
    }

    func makeBasis(bytes: Int) -> Data {
        // Deterministic byte pattern: position mod 251 (a prime) so each chunk
        // has a distinct and checkable byte sequence, yet the pattern is cheap
        // to generate without large allocations.
        Data((0..<bytes).map { UInt8($0 % 251) })
    }

    /// The v2 shape as it exists on every estate created before chunking:
    /// no `part_index`, and a TWO-column primary key.
    var legacySchemaV2: SchemaDeclaration {
        SchemaDeclaration(
            kitID: "CorpusKitBasis",
            version: 2,
            tables: [
                TableDeclaration(
                    name: "corpus_provider_basis",
                    columns: [
                        .text("model_id", nullable: false),
                        .text("model_version", nullable: false),
                        .blob("basis", nullable: false),
                        .timestamp("trained_at", nullable: false),
                        .int("trained_chunk_count", nullable: false),
                        .json("ext", nullable: true)
                    ],
                    primaryKey: ["model_id", "model_version"]
                )
            ],
            indices: [],
            migrations: []
        )
    }
}
