// Model registry rows and a raw is_active writer shared by the registry active-bit tests.
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

enum ModelRegistryRows {
    static func encoder(_ id: String, _ bitmap: Int64 = 0) -> EncoderModelRow {
        EncoderModelRow(modelID: id, modelVersion: "r1", dim: 384, queryPrefix: "", docPrefix: "",
                        pooling: .mean, tokenizerHash: "hash", windowWords: 60, overlapDivisor: 2,
                        maxSpans: 32, maxSequence: 256, stateBitmap: bitmap)
    }

    static func recipe(_ id: String, _ bitmap: Int64 = 0) -> FactExtractorModelRow {
        FactExtractorModelRow(recipeID: id, providerID: "provider", modelID: "model", modelVersion: "r1",
                              schemaVersion: "v1", extractorKind: "closure", maximumInputCharacters: 1000,
                              maximumFactsPerSource: 16, stateBitmap: bitmap)
    }

    static func setStoredBitmap(_ storage: SQLiteStorage, table: String, key: String, id: String,
                                value: Int64) async throws {
        _ = try await storage.rowStore.update(table: table, values: ["is_active": .int(value)],
            where: .eq(Column(table: table, name: key), .text(id)))
    }
}
