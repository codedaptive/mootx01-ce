import Foundation
import FactExtractionKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import GeniusLocusKit

@Suite("Partial canonical fact acceptance")
struct PartialCanonicalFactAcceptanceTests {
    @Test("qualified rank precedes completeness and equal-rank complete results replace partial facts")
    func qualifiedRankThenCompleteness() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: DerivationStore.schemaDeclaration)
        let store = DerivationStore(storage: storage)
        let text = "A recorded fact with missing relations."
        let revision = SourceRevision(estateID: "test", sourceID: "source",
            contentDigest: DerivationIdentity.contentDigest(text), contextRevision: "content-kind:0")
        let source = DerivationSourceSnapshot(revision: revision, text: text, eligible: true)
        let shape = FactShapeCatalog.shapes[0].id
        let work = WorkKey(sourceRevision: revision, taskID: FactDerivationAdapter.taskID,
            semanticRecipeID: FactDerivationAdapter.typedSemanticRecipeID, catalogID: FactShapeCatalog.catalogID,
            targetPolicyRevision: FactDerivationAdapter.typedTargetPolicyRevision)
        let policy = DerivationAcceptancePolicy(taskID: work.taskID, semanticRecipeID: work.semanticRecipeID,
            catalogID: work.catalogID, targetPolicyRevision: work.targetPolicyRevision,
            qualityRanks: ["strong": 100, "weak": 1])
        // Store selection test: the domain validator is injected separately.
        let bytes = Data(#"{"facts":[{"id":"grounded"}]}"#.utf8)
        let ref = DerivationArtifactRef(artifactID: "canonical-facts-v1", kind: "kg-canonical-facts.v1",
            digest: DerivationIdentity.rawDigest(bytes), byteCount: bytes.count)
        func envelope(complete: Bool, quality: String) throws -> DerivationResult {
            try DerivationResult(workKey: work, producerDeviceID: "local", packageID: "model",
                providerRecipeID: "recipe", qualityProfileID: quality,
                outcome: complete ? .completeWithResults : .partial,
                coverage: .init(requestedShapeIDs: [shape], coveredRangesByShape: complete
                    ? [shape: [.init(start: 0, end: text.utf8.count)]] : [:], complete: complete),
                artifactRefs: [ref], createdAt: 1)
        }
        let partial = try envelope(complete: false, quality: "strong")
        let weakComplete = try envelope(complete: true, quality: "weak")
        let complete = try envelope(complete: true, quality: "strong")
        // Exercise both arrival directions across rank and completeness.
        let sequence = [(weakComplete, weakComplete), (partial, partial), (weakComplete, partial),
                        (complete, complete), (partial, complete)]
        for (result, expected) in sequence {
            try await store.stage(result)
            try await store.stagePart(.init(resultID: result.resultID, artifactID: ref.artifactID, partIndex: 0, bytes: bytes))
            let preparation = try await store.prepare(resultID: result.resultID, source: source,
                policy: policy, validateArtifacts: { _, artifacts, _ in artifacts["canonical-facts-v1"] == bytes })
            let prepared = try #require(preparation.prepared)
            _ = try await storage.transaction(isolation: .serializable) { transaction in
                try await DerivationStore.commit(prepared, currentSource: source, rowStore: transaction.rowStore)
            }
            #expect(try await store.accepted(workKey: work)?.resultID == expected.resultID)
        }
        #expect(try await store.accepted(workKey: work)?.resultID == complete.resultID)
        #expect(!partial.coverage.complete)
    }

    /// A store with the derivation schema and a stand-in `kg_facts` table (the
    /// estate's LocusKit table, reduced to the column the discard reads), and
    /// a staged, part-carrying result for one work key at `quality`.
    private struct StoreFixture {
        let storage: InMemoryStorage
        let store: DerivationStore
        let source: DerivationSourceSnapshot
        let work: WorkKey
        let policy: DerivationAcceptancePolicy
        let bytes = Data(#"{"facts":[{"id":"grounded"}]}"#.utf8)
        init() async throws {
            storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            try await storage.open(schema: DerivationStore.schemaDeclaration)
            try await storage.open(schema: SchemaDeclaration(kitID: "kg-facts-stand-in", version: 1, tables: [
                TableDeclaration(name: "kg_facts", columns: [.text("id"), .text("derivation_result_id")], primaryKey: ["id"])]))
            store = DerivationStore(storage: storage)
            let text = "A recorded fact."
            let revision = SourceRevision(estateID: "test", sourceID: "source",
                contentDigest: DerivationIdentity.contentDigest(text), contextRevision: "content-kind:0")
            source = DerivationSourceSnapshot(revision: revision, text: text, eligible: true)
            work = WorkKey(sourceRevision: revision, taskID: FactDerivationAdapter.taskID,
                semanticRecipeID: FactDerivationAdapter.typedSemanticRecipeID, catalogID: FactShapeCatalog.catalogID,
                targetPolicyRevision: FactDerivationAdapter.typedTargetPolicyRevision)
            policy = DerivationAcceptancePolicy(taskID: work.taskID, semanticRecipeID: work.semanticRecipeID,
                catalogID: work.catalogID, targetPolicyRevision: work.targetPolicyRevision,
                qualityRanks: ["strong": 100, "weak": 1])
        }
        func staged(_ quality: String, createdAt: Int64, recipe: String = "recipe",
                    complete: Bool = true) async throws -> DerivationResult {
            let shape = FactShapeCatalog.shapes[0].id
            let ref = DerivationArtifactRef(artifactID: "canonical-facts-v1", kind: "kg-canonical-facts.v1",
                digest: DerivationIdentity.rawDigest(bytes), byteCount: bytes.count)
            let result = try DerivationResult(workKey: work, producerDeviceID: "local", packageID: "model",
                providerRecipeID: recipe, qualityProfileID: quality, outcome: complete ? .completeWithResults : .partial,
                coverage: .init(requestedShapeIDs: [shape], coveredRangesByShape: complete
                    ? [shape: [.init(start: 0, end: source.text.utf8.count)]] : [:],
                    complete: complete), artifactRefs: [ref], createdAt: createdAt)
            try await store.stage(result)
            try await store.stagePart(.init(resultID: result.resultID, artifactID: ref.artifactID, partIndex: 0, bytes: bytes))
            return result
        }
        /// Commits `result` with `active` as this device's active fact-extractor recipe.
        func commit(_ result: DerivationResult, active: String? = nil) async throws -> DerivationDisposition {
            let preparation = try await store.prepare(resultID: result.resultID, source: source,
                policy: policy.withActiveProviderRecipe(active), validateArtifacts: { [bytes] _, artifacts, _ in artifacts["canonical-facts-v1"] == bytes })
            let prepared = try #require(preparation.prepared)
            return try await storage.transaction(isolation: .serializable) { transaction in
                try await DerivationStore.commit(prepared, currentSource: source, rowStore: transaction.rowStore)
            }
        }
        /// Commits `result` through `commitReplacingInvalid`, naming `invalid`.
        func commitReplacing(_ result: DerivationResult, invalid: String) async throws -> DerivationDisposition {
            let preparation = try await store.prepare(resultID: result.resultID, source: source,
                policy: policy, validateArtifacts: { [bytes] _, artifacts, _ in artifacts["canonical-facts-v1"] == bytes })
            let prepared = try #require(preparation.prepared)
            return try await storage.transaction(isolation: .serializable) { transaction in
                try await DerivationStore.commitReplacingInvalid(prepared, currentSource: source,
                    rowStore: transaction.rowStore, invalidResultID: invalid)
            }
        }
        func rows(_ table: String, _ column: String, _ id: String) async throws -> Int {
            try await storage.rowStore.count(table: table, where: .eq(Column(table: table, name: column), .text(id)))
        }
    }

    @Test("discarding keeps a result an acceptance or a fact names and removes an unreferenced one with its parts")
    func discardKeepsReferencedResults() async throws {
        let f = try await StoreFixture()
        let accepted = try await f.staged("strong", createdAt: 1)
        #expect(try await f.commit(accepted) == .accepted)
        #expect(try await f.store.discardUnaccepted(resultID: accepted.resultID) == false, "an acceptance names it")
        #expect(try await f.rows("derivation_results", "id", accepted.resultID) == 1)
        let filed = try await f.staged("weak", createdAt: 2)
        _ = try await f.storage.rowStore.insert(table: "kg_facts", values: ["id": .text("fact"), "derivation_result_id": .text(filed.resultID)])
        #expect(try await f.store.discardUnaccepted(resultID: filed.resultID) == false, "a filed fact names it")
        #expect(try await f.rows("derivation_results", "id", filed.resultID) == 1)
        let loose = try await f.staged("weak", createdAt: 3)
        #expect(try await f.store.discardUnaccepted(resultID: loose.resultID))
        #expect(try await f.rows("derivation_results", "id", loose.resultID) == 0)
        #expect(try await f.rows("derivation_result_parts", "result_id", loose.resultID) == 0)
    }

    /// `commitReplacingInvalid`: a result that
    /// re-derives a work key replaces the accepted result it names whatever
    /// the rank, where `commit` retains the higher-ranked pointer; naming a
    /// result the pointer does not hold ranks as `commit` does. Rust twin:
    /// `commit_replacing_invalid_skips_the_ranking_tiers`.
    @Test func commitReplacingInvalidSkipsTheRankingTiers() async throws {
        let f = try await StoreFixture()
        let held = try await f.staged("strong", createdAt: 1)
        #expect(try await f.commit(held) == .accepted)
        let weaker = try await f.staged("weak", createdAt: 2)
        #expect(try await f.commit(weaker) == .retained, "a lower rank never replaces by `commit`")
        #expect(try await f.commitReplacing(weaker, invalid: "some-other-result") == .retained)
        #expect(try await f.commitReplacing(weaker, invalid: held.resultID) == .accepted)
        #expect(try await f.store.accepted(workKey: f.work)?.resultID == weaker.resultID)
    }

    @Test("equal-rank complete results select the lower identity in either arrival order", arguments: [false, true])
    func equalRankCompleteResultsSelectTheLowerIdentity(secondArrivesLower: Bool) async throws {
        let f = try await StoreFixture()
        let one = try await f.staged("strong", createdAt: 1), two = try await f.staged("strong", createdAt: 2)
        let (lower, higher) = one.resultID < two.resultID ? (one, two) : (two, one)
        let (first, second) = secondArrivesLower ? (higher, lower) : (lower, higher)
        _ = try await f.commit(first)
        _ = try await f.commit(second)
        #expect(try await f.store.accepted(workKey: f.work)?.resultID == lower.resultID,
            "every device converges on the lower identity")
    }

    @Test("at equal rank the active recipe's result is selected, whichever identity is lower and whichever arrives first",
          arguments: [("old", false), ("old", true), ("new", false), ("new", true)])
    func equalRankActiveRecipeWins(active: String, activeArrivesFirst: Bool) async throws {
        let f = try await StoreFixture()
        let old = try await f.staged("strong", createdAt: 1, recipe: "old")
        let new = try await f.staged("strong", createdAt: 2, recipe: "new")
        let (winner, loser) = active == "new" ? (new, old) : (old, new)
        let (first, second) = activeArrivesFirst ? (winner, loser) : (loser, winner)
        #expect(try await f.commit(first, active: active) == .accepted)
        #expect(try await f.commit(second, active: active) == (activeArrivesFirst ? .retained : .accepted))
        #expect(try await f.store.accepted(workKey: f.work)?.resultID == winner.resultID,
            "the active recipe wins (its identity is \(winner.resultID < loser.resultID ? "lower" : "higher"))")
    }

    @Test("completeness still wins over the active recipe at equal rank, in either direction", arguments: [false, true])
    func completenessBeatsTheActiveRecipe(activeIsPartial: Bool) async throws {
        let f = try await StoreFixture()
        // The held result is the active recipe's when it is the partial one, and the
        // other recipe's when the partial challenger is the active one.
        let held = try await f.staged("strong", createdAt: 1, recipe: activeIsPartial ? "new" : "old", complete: !activeIsPartial)
        let challenger = try await f.staged("strong", createdAt: 2, recipe: activeIsPartial ? "old" : "new", complete: activeIsPartial)
        #expect(try await f.commit(held, active: "new") == .accepted)
        #expect(try await f.commit(challenger, active: "new") == (activeIsPartial ? .accepted : .retained))
        let complete = activeIsPartial ? challenger : held
        #expect(try await f.store.accepted(workKey: f.work)?.resultID == complete.resultID,
            "the complete result is selected over the active recipe's partial one")
    }

    @Test("a higher qualified rank still wins over the active recipe", arguments: [false, true])
    func higherRankBeatsTheActiveRecipe(activeArrivesFirst: Bool) async throws {
        let f = try await StoreFixture()
        let ranked = try await f.staged("strong", createdAt: 1, recipe: "old")
        let active = try await f.staged("weak", createdAt: 2, recipe: "new")
        let (first, second) = activeArrivesFirst ? (active, ranked) : (ranked, active)
        _ = try await f.commit(first, active: "new")
        _ = try await f.commit(second, active: "new")
        #expect(try await f.store.accepted(workKey: f.work)?.resultID == ranked.resultID)
    }

    @Test("replaying the same recipe with the same content changes nothing, whichever identity is lower",
          arguments: [false, true])
    func sameRecipeReplayIsANoOp(lowerArrivesSecond: Bool) async throws {
        let f = try await StoreFixture()
        let one = try await f.staged("strong", createdAt: 1, recipe: "new")
        let two = try await f.staged("strong", createdAt: 2, recipe: "new")
        let (lower, higher) = one.resultID < two.resultID ? (one, two) : (two, one)
        let (held, replay) = lowerArrivesSecond ? (higher, lower) : (lower, higher)
        #expect(try await f.commit(held, active: "new") == .accepted)
        let pointer = try await f.storage.rowStore.query(table: "derivation_acceptance", where: nil,
            orderBy: [], limit: nil, offset: nil).map(\.values)
        #expect(try await f.commit(replay, active: "new") == .retained)
        #expect(try await f.storage.rowStore.query(table: "derivation_acceptance", where: nil,
            orderBy: [], limit: nil, offset: nil).map(\.values) == pointer, "the acceptance pointer is not written")
        #expect(try await f.store.accepted(workKey: f.work)?.resultID == held.resultID)
    }

    @Test("an acceptance whose result row is gone selects nothing; the next result replaces it")
    func acceptancePointingAtAMissingResultIsReplaced() async throws {
        let f = try await StoreFixture()
        let strong = try await f.staged("strong", createdAt: 1)
        #expect(try await f.commit(strong) == .accepted)
        // The result's delete arrives (a peer discarded or retracted it).
        _ = try await f.storage.rowStore.delete(table: "derivation_result_parts",
            where: .eq(Column(table: "derivation_result_parts", name: "result_id"), .text(strong.resultID)))
        _ = try await f.storage.rowStore.delete(table: "derivation_results",
            where: .eq(Column(table: "derivation_results", name: "id"), .text(strong.resultID)))
        let weak = try await f.staged("weak", createdAt: 2)
        #expect(try await f.commit(weak) == .accepted, "a lower rank replaces a pointer to nothing")
        #expect(try await f.store.accepted(workKey: f.work)?.resultID == weak.resultID)
    }
}
