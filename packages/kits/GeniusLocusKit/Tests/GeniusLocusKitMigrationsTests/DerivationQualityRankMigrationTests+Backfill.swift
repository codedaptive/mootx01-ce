import Foundation
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing

// DerivationQualityRankMigrationTests: the rank backfill and the derivation outcome spelling backfill.

extension DerivationQualityRankMigrationTests {
    @Test("the backfill copies each acceptance pointer's rank onto its result, once")
    func backfillIsIdempotent() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: DerivationStore.schemaDeclaration)
        func result(_ id: String, rank: TypedValue) -> [String: TypedValue] {
            ["id": .text(id), "result_digest": .text("d-\(id)"), "work_key_digest": .text("w-\(id)"), "source_id": .text("s"),
             "task_id": .text("fact-extraction"), "quality_profile_id": .text("p"), "outcome": .text("completeEmpty"),
             "created_at": .int(1), "envelope": .blob(Data("{}".utf8)), "quality_rank": rank]
        }
        func pointer(_ id: String, names resultID: String, rank: Int64) -> [String: TypedValue] {
            ["id": .text(id), "work_key_digest": .text("w-\(resultID)"), "result_id": .text(resultID),
             "result_digest": .text("d-\(resultID)"), "source_revision_digest": .text("r"),
             "quality_rank": .int(rank), "outcome": .text("completeEmpty")]
        }
        // Accepted before 1.16 (no rank), already ranked, retained (no
        // pointer), and a pointer whose result is gone.
        for row in [result("accepted", rank: .null), result("ranked", rank: .int(4)), result("retained", rank: .null)] {
            _ = try await storage.rowStore.insert(table: "derivation_results", values: row)
        }
        for row in [pointer("p1", names: "accepted", rank: 7), pointer("p2", names: "ranked", rank: 4),
                    pointer("p3", names: "gone", rank: 2)] {
            _ = try await storage.rowStore.insert(table: "derivation_acceptance", values: row)
        }
        let first = try await DerivationQualityRankBackfill.run(storage: storage)
        #expect(first.examined == 3 && first.backfilled == 1 && first.current == 1 && first.missing == 1)
        func rank(_ id: String) async throws -> TypedValue? {
            try await storage.rowStore.query(table: "derivation_results",
                where: .eq(Column(table: "derivation_results", name: "id"), .text(id)), orderBy: [], limit: 1, offset: nil)
                .first?["quality_rank"]
        }
        #expect(try await rank("accepted") == .int(7))
        #expect(try await rank("ranked") == .int(4))
        let retained = try await rank("retained")
        #expect(retained == nil || retained == .null, "an unranked retained result stays unranked")
        let second = try await DerivationQualityRankBackfill.run(storage: storage)
        #expect(second.examined == 3 && second.backfilled == 0 && second.current == 2 && second.missing == 1)
    }

    /// Rust twin: `camel_case_derivation_outcomes_are_rewritten_to_the_stored_spelling_once`.
    @Test("camelCase derivation outcomes are rewritten to the stored spelling, once")
    func outcomeSpellingIsRewrittenOnce() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: DerivationStore.schemaDeclaration)
        for (id, outcome) in [("a", "completeEmpty"), ("b", "complete_empty"), ("c", "completeWithResults"), ("d", "partial")] {
            _ = try await storage.rowStore.insert(table: "derivation_results", values:
                ["id": .text(id), "result_digest": .text("d-\(id)"), "work_key_digest": .text("w-\(id)"), "source_id": .text("s"),
                 "task_id": .text("fact-extraction"), "quality_profile_id": .text("p"), "outcome": .text(outcome),
                 "created_at": .int(1), "envelope": .blob(Data("{}".utf8)), "quality_rank": .null])
        }
        _ = try await storage.rowStore.insert(table: "derivation_acceptance", values:
            ["id": .text("p"), "work_key_digest": .text("w-a"), "result_id": .text("a"), "result_digest": .text("d-a"),
             "source_revision_digest": .text("r"), "quality_rank": .int(1), "outcome": .text("filteredNegative")])
        var expected = DerivationOutcomeSpellingReport(); expected.results = 2; expected.acceptances = 1
        #expect(try await DerivationOutcomeSpellingBackfill.run(storage: storage) == expected)
        func outcome(_ table: String, _ id: String) async throws -> TypedValue? {
            try await storage.rowStore.query(table: table, where: .eq(Column(table: table, name: "id"), .text(id)),
                orderBy: [], limit: 1, offset: nil).first?["outcome"]
        }
        for (id, want) in [("a", "complete_empty"), ("b", "complete_empty"), ("c", "complete_with_results"), ("d", "partial")] {
            #expect(try await outcome("derivation_results", id) == .text(want))
        }
        #expect(try await outcome("derivation_acceptance", "p") == .text("filtered_negative"))
        #expect(try await DerivationOutcomeSpellingBackfill.run(storage: storage) == DerivationOutcomeSpellingReport())
        let unopened = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        #expect(try await DerivationOutcomeSpellingBackfill.run(storage: unopened) == DerivationOutcomeSpellingReport())
    }

    @Test("an estate before GeniusLocusKitDerivations v2 has nothing to backfill")
    func backfillSkipsAnUnmigratedEstate() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        #expect(try await DerivationQualityRankBackfill.run(storage: storage) == DerivationQualityRankBackfillReport())
    }
}
