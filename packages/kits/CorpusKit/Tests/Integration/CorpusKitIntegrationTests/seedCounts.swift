import CorpusKit
import Foundation
import PersistenceKit
import Testing

func seedCounts(_ storage: any Storage, version: Int, withManifest: Bool = true) async throws {
    let firstVersion = [
        "corpus_provider_counts": 1, "corpus_provider_count_references": 2, "corpus_provider_vocab": 3,
        "corpus_provider_term_dictionary": 4, "corpus_provider_term_payload": 4
    ]
    try await storage.migrate(to: SchemaDeclaration(
        kitID: "CorpusKitCounts", version: version,
        tables: try CorpusProviderCountsStore.schemaDeclaration.tables.filter {
            try #require(firstVersion[$0.name]) <= version
        }))
    if withManifest {
        try await storage.migrate(to: SchemaDeclaration(kitID: "UpgradeCountsManifest", version: 1, tables: [
            TableDeclaration(
                name: "manifest", columns: [.text("key", nullable: false), .text("value", nullable: false)],
                primaryKey: ["key"])
        ]))
    }
    for (model, docs, terms) in [("random-indexing-v1", 42, 17), ("lsa-v1", 7, 9)] {
        _ = try await storage.rowStore.insert(table: "corpus_provider_counts", values: [
            "model_id": .text(model), "model_version": .text("1.1.0"),
            "counts": .blob(Data([UInt8(docs)])),
            "doc_count": .int(Int64(docs)), "vocab_size": .int(Int64(terms)),
            "updated_at": .timestamp(UpgradeCorpusSchemaTests.storeRowsNow)
        ])
    }
    guard version >= 3 else { return }
    _ = try await storage.rowStore.insert(table: "corpus_provider_vocab", values: [
        "model_id": .text("random-indexing-v1"), "model_version": .text("1.1.0"),
        "term": .text("harbour"), "vector": .blob(Data([1, 2, 3]))
    ])
}
