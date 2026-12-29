import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

// Identity refresh of a machine fact at each active-cluster state raw, through
// the public publication path (`DrawerStore.publishExtractedFacts`).
//
// LOCUSKIT_SPEC § FACT_EXTRACTION, Identity refresh: "Publication of a fact whose
// id is stored, naming the same claim, refreshes an active-cluster machine row in
// place", and the refresh appends one audit event, verb mutate. The active
// cluster is state raws 0-3 (active, pending, contested, accepted), and the
// publication's own predicate (`isRefreshableFactRow`) admits all four.
//
// The refresh write is admitted as verb mutate with the stored adjective bitmap
// as its prior. SubstrateLib's lifecycle table makes mutate a self-loop on all
// four Cluster-A states. Each test proves that re-publication keeps the id,
// the state and the trust raw, rewrites the extractor model version, files no
// new row and appends exactly one mutate event.
//
// The fixtures write each state raw directly to adjective bits 0-5 so the
// refresh is tested independently of state-transition setup. The accepted
// fixture also writes trust raw 4 (derived) to bits 18-23 and checks the stored
// trust is in 3-5 before re-publication, satisfying S-1. Other adjective fields
// are preserved.

@Suite("Identity refresh at each active-cluster state raw", .scratchDirectory)
struct FactIdentityRefreshStateTests {

    private let filedAt = Date(timeIntervalSince1970: 1_790_000_000)
    private let schema = "kgfact-extraction-v1"
    private let content = "Jack's birthday is June 20th."

    /// One stored machine fact at `raw`, ready for a re-publication that is due
    /// to refresh it.
    private struct Fixture: Sendable {
        let store: DrawerStore
        let sourceID: String
        let factID: String
        let eventsBefore: Int
    }

    /// The claim the extractor publishes, under recipe model version `version`.
    private func claim(_ id: String, sourceID: String, version: String) -> KGFact {
        KGFact(id: id, subject: "Jack", predicate: "birthday", object: "June 20th",
               sourceDrawerID: sourceID, evidenceQuote: "Jack's birthday is June 20th",
               extractorModelVersion: version, extractionSchemaVersion: schema, filedAt: filedAt)
    }

    private func recipe(_ id: String, version: String) -> FactExtractorModelRow {
        FactExtractorModelRow(recipeID: id, providerID: "test-provider", modelID: "test-model",
                              modelVersion: version, schemaVersion: schema, extractorKind: "closure",
                              maximumInputCharacters: 16_384, maximumFactsPerSource: 16)
    }

    /// Publishes the claim under recipe r1, moves the stored row to `raw`, then
    /// activates recipe r2, which clears the source's extraction debt (bit 28)
    /// so the next publication is not a replay.
    private func storedFact(atRaw raw: Int64) async throws -> Fixture {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let store = try await DrawerStore(storage: storage, now: filedAt)
        let recipes = FactExtractorModelStore(storage: storage)
        try await recipes.upsert(recipe("recipe-r1", version: "r1"))
        _ = try await recipes.activate(recipeID: "recipe-r1")
        let sourceID = TestStorage.tid("refresh-state-source-\(raw)")
        try await store.addDrawer(Drawer(id: sourceID, content: content,
                                         parentNodeId: TestStorage.tid("room-refresh-state"),
                                         addedBy: "bilby", filedAt: filedAt,
                                         embeddingModelID: "test-v1", udcCode: "001"), now: filedAt)
        let factID = "refresh-state-fact-\(raw)"
        let filed = try await store.publishExtractedFacts(
            sourceID: sourceID, expectedContent: content, recipeID: "recipe-r1",
            facts: [claim(factID, sourceID: sourceID, version: "r1")], now: filedAt)
        #expect(filed == 1)

        // State occupies adjective bits 0-5. The accepted fixture needs derived
        // trust (raw 4, bits 18-23) to satisfy S-1; all other fields stay intact.
        let stored = try #require(try await store.getKGFact(id: factID))
        var adjective = (stored.adjectiveBitmap & ~63) | raw
        if raw == 3 {
            adjective = (adjective & ~(63 << 18)) | (4 << 18)
        }
        _ = try await storage.rowStore.update(
            table: "kg_facts",
            values: ["adjectiveBitmap": .bitmap(adjective)],
            where: .eq(Column(table: "kg_facts", name: "id"), .text(factID)))
        if raw == 3 {
            let accepted = try #require(try await store.getKGFact(id: factID))
            let trustRaw = (accepted.adjectiveBitmap >> 18) & 63
            #expect((3...5).contains(trustRaw), "accepted fixture must satisfy S-1: trust raw \(trustRaw)")
        }

        try await recipes.upsert(recipe("recipe-r2", version: "r2"))
        _ = try await recipes.activate(recipeID: "recipe-r2")
        let before = try await store.auditEventsForRow(RowKeyDerivation.deterministicRowKey(from: factID))
        return Fixture(store: store, sourceID: sourceID, factID: factID,
                       eventsBefore: before.count)
    }

    /// Re-publishes the same claim under recipe r2 and asserts the SPEC
    /// behaviour: the publication succeeds and files no new row, the row keeps
    /// its id, its state raw and its trust raw, the extractor model version is
    /// rewritten, and exactly one new audit event, verb mutate, is appended for the row.
    private func republishRefreshes(_ fixture: Fixture, raw: Int64) async throws {
        let before = try #require(try await fixture.store.getKGFact(id: fixture.factID))
        let trustRawBefore = (before.adjectiveBitmap >> 18) & 63
        let filed = try await fixture.store.publishExtractedFacts(
            sourceID: fixture.sourceID, expectedContent: content, recipeID: "recipe-r2",
            facts: [claim(fixture.factID, sourceID: fixture.sourceID, version: "r2")],
            now: filedAt.addingTimeInterval(60))
        #expect(filed == 0, "state raw \(raw): the refresh files no new row")
        let row = try #require(try await fixture.store.getKGFact(id: fixture.factID))
        #expect(row.id == fixture.factID)
        #expect(row.adjectiveBitmap & 63 == raw, "state raw \(raw): state now \(row.adjectiveBitmap & 63)")
        let trustRaw = (row.adjectiveBitmap >> 18) & 63
        #expect(trustRaw == trustRawBefore, "state raw \(raw): the trust raw is kept")
        #expect(row.extractorModelVersion == "r2", "state raw \(raw): version \(row.extractorModelVersion)")
        let events = try await fixture.store.auditEventsForRow(
            RowKeyDerivation.deterministicRowKey(from: fixture.factID))
        let appended = events.dropFirst(fixture.eventsBefore)
        #expect(appended.count == 1, "state raw \(raw): \(appended.count) new audit events")
        #expect(appended.map(\.verb) == ["mutate"], "state raw \(raw): verbs \(appended.map(\.verb))")
    }

    @Test("raw 0 (active): re-publication refreshes the row in place with one mutate event")
    func activeRowRefreshes() async throws {
        try await republishRefreshes(try await storedFact(atRaw: 0), raw: 0)
    }

    @Test("raws 1-3 (pending, contested, accepted): re-publication refreshes the row in place with one mutate event",
          arguments: [Int64(1), 2, 3])
    func activeClusterRowRefreshes(_ raw: Int64) async throws {
        let fixture = try await storedFact(atRaw: raw)
        try await republishRefreshes(fixture, raw: raw)
    }
}
