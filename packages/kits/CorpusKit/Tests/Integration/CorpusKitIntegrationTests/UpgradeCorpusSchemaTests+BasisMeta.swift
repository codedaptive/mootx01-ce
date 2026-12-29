import CorpusKitSchemaMigrations
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import Testing
@testable import CorpusKit

extension UpgradeCorpusSchemaTests {
#if CORPUSKIT_STANDALONE_PASSAGES
    static let standaloneBeforeMeta = 20
#else
    static let standaloneBeforeMeta = 19
#endif

    @Test(arguments: [
        (BasisStore.schemaDeclaration, 4),
        (CorpusSchemaLegacyProfiles.attached, 16),
        (CorpusSchemaLegacyProfiles.standalone(passageIndexing: false), UpgradeCorpusSchemaTests.standaloneBeforeMeta),
    ], [true, false])
    func basisMetaHopFillsOneRowPerBasisFromPartZero(
        _ start: (SchemaDeclaration, Int), _ populated: Bool
    ) async throws {
        let (current, stored) = start
        let storage = try makeScratchStorage()
        try await storage.migrate(to: SchemaDeclaration(
            kitID: current.kitID, version: stored,
            tables: current.tables.filter { $0.name != "corpus_provider_basis_meta" },
            indices: current.indices))
        if populated {
            let parts: [(String, Int64, TimeInterval, Int64)] = [
                ("multi", 2, 1_760_000_000, 5), ("multi", 0, 1_750_000_000, 42),
                ("multi", 1, 1_760_000_000, 5), ("single", 0, 1_740_000_000, 17),
            ]
            for (model, part, trainedAt, trained) in parts {
                _ = try await storage.rowStore.insert(table: "corpus_provider_basis", values: [
                    "model_id": .text(model), "model_version": .text("1.0.0"), "part_index": .int(part),
                    "basis": .blob(Data(repeating: 1, count: 8)),
                    "trained_at": .timestamp(Date(timeIntervalSince1970: trainedAt)),
                    "trained_chunk_count": .int(trained),
                ])
            }
        }
        try #require(try await storage.tableExists("corpus_provider_basis_meta") == false)

        try await upgrade(storage)

        #expect(try await storage.currentSchemaVersion(for: current.kitID) == stored + 1)
        let rows = try await storage.rowStore.query(
            table: "corpus_provider_basis_meta", where: nil,
            orderBy: [OrderClause(
                column: Column(table: "corpus_provider_basis_meta", name: "model_id"), direction: .ascending)],
            limit: nil, offset: nil).map(\.values)
        let expected: [[String: TypedValue]] = [
            ["model_id": .text("multi"), "model_version": .text("1.0.0"),
             "trained_at": .timestamp(Date(timeIntervalSince1970: 1_750_000_000)), "trained_chunk_count": .int(42)],
            ["model_id": .text("single"), "model_version": .text("1.0.0"),
             "trained_at": .timestamp(Date(timeIntervalSince1970: 1_740_000_000)), "trained_chunk_count": .int(17)],
        ]
        #expect(rows == (populated ? expected : []))
        await storage.close()
    }
}
