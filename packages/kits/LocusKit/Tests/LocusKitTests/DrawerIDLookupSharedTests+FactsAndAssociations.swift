// DrawerIDLookupSharedTests+FactsAndAssociations.swift

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension DrawerIDLookupSharedTests {

    // MARK: - 7. Fact source reads and writes

    /// `kgFacts(forDrawerID:)` and `kgFacts(sourceDrawerIDEq:)` find facts whose source is stored in the
    /// other spelling, keep the stored source text, and match fact ids exactly.
    @Test("fact_source_reads_match_other_spelling", arguments: backends)
    func fact_source_reads_match_other_spelling(_ backend: String) async throws {
        let h = try await lookupHarness(backend)
        let fact = TestStorage.tid("fact-source-reads")
        try await h.store.addKGFact(KGFact(id: fact, subject: "s", predicate: "p", object: "o",
                                           sourceDrawerID: vectorLower, filedAt: lookupEpoch))
        let byDrawer = try await h.store.kgFacts(forDrawerID: vectorUpper)
        #expect(byDrawer.map(\.id) == [fact], "\(backend): the upper drawer finds the lowercase-sourced fact")
        #expect(byDrawer.first?.sourceDrawerID == vectorLower, "\(backend): the source is returned as stored")
        let byFilter = try await h.store.kgFacts(sourceDrawerIDEq: vectorUpper)
        #expect(byFilter.map(\.id) == [fact], "\(backend): the source filter finds the lowercase-sourced fact")
        #expect(try await h.store.kgFacts(sourceDrawerIDEq: vectorLower).map(\.id) == [fact],
                "\(backend): the stored spelling still finds the fact")
    }

    /// Withdrawing a fact whose source is stored in the other spelling anchors its audit event to the
    /// source drawer's lattice.
    @Test("fact_source_anchor_follows_other_spelling_on_withdraw", arguments: backends)
    func fact_source_anchor_follows_other_spelling_on_withdraw(_ backend: String) async throws {
        let h = try await lookupHarness(backend)
        try await plantLookupDrawer(h, id: vectorUpper, udcCode: "5", wikidataQID: "Q1")
        let fact = TestStorage.tid("fact-anchor")
        try await h.store.addKGFact(KGFact(id: fact, subject: "s", predicate: "p", object: "o",
                                           sourceDrawerID: vectorLower, filedAt: lookupEpoch))
        try await h.store.withdrawKGFact(id: fact, changedBy: "test", now: lookupEpoch.addingTimeInterval(50))
        let events = try await h.base.auditLog.eventsForRow(RowKeyDerivation.deterministicRowKey(from: fact))
        #expect(events.last?.afterLatticeAnchor == SubstrateTypes.LatticeAnchor.udcQid("5", qid: "Q1"),
                "\(backend): the withdrawal anchors to the other-spelling source drawer's lattice")
    }

    /// Fact ids stay exact: a fact stored in one spelling is not withdrawn or accepted by the other.
    @Test("fact_id_stays_exact_on_withdraw_and_accept", arguments: backends)
    func fact_id_stays_exact_on_withdraw_and_accept(_ backend: String) async throws {
        let h = try await lookupHarness(backend)
        try await h.store.addKGFact(KGFact(id: vectorUpper, subject: "s", predicate: "p", object: "o",
                                           sourceDrawerID: "", filedAt: lookupEpoch))
        await #expect(throws: LocusKitError.self) {
            try await h.store.withdrawKGFact(id: vectorLower, changedBy: "test", now: lookupEpoch)
        }
        await #expect(throws: LocusKitError.self) {
            try await h.store.acceptKGFact(id: vectorLower, changedBy: "test", now: lookupEpoch)
        }
    }

    // MARK: - 8. Associations

    /// `hasAssociationBetweenDrawers` finds an association whose endpoints are stored in the other
    /// spelling, in either direction, and not one that is tombstoned.
    @Test("associations_match_other_spelling", arguments: backends)
    func associations_match_other_spelling(_ backend: String) async throws {
        let h = try await lookupHarness(backend)
        let id = TestStorage.tid("association-edge")
        try await h.store.addAssociation(lookupAssociation(id, source: vectorLower, target: secondUpper))
        let forward = try await h.store.hasAssociationBetweenDrawers(drawerIdA: vectorUpper, drawerIdB: secondLower)
        #expect(forward, "\(backend): the forward direction matches in either spelling")
        let reverse = try await h.store.hasAssociationBetweenDrawers(drawerIdA: secondLower, drawerIdB: vectorUpper)
        #expect(reverse, "\(backend): the reverse direction matches in either spelling")
        try await setLookupColumn(h.base, "associations", idColumn: "id", id: id,
                                  "tombstonedAt", .timestamp(lookupEpoch))
        let tombstoned = try await h.store.hasAssociationBetweenDrawers(drawerIdA: vectorUpper, drawerIdB: secondLower)
        #expect(!tombstoned, "\(backend): a tombstoned association is not found")
    }

    // MARK: - 9. Regrade and canonical deletion

    /// The regrade backfill finds an accepted fact's source stored in the other spelling and demotes
    /// the fact the source's tier now requires.
    @Test("regrade_backfill_finds_other_spelling_source", arguments: backends)
    func regrade_backfill_finds_other_spelling_source(_ backend: String) async throws {
        let h = try await lookupEstateHarness(backend)
        try await plantLookupDrawer(h, id: vectorUpper, tier: .restricted)
        let fact = TestStorage.tid("regrade-fact")
        try await h.store.addKGFact(KGFact(id: fact, subject: "s", predicate: "p", object: "o",
                                           sourceDrawerID: vectorLower,
                                           adjectiveBitmap: Int64(RowState.accepted.rawValue), filedAt: lookupEpoch))
        let demoted = try await AcceptedFactRegrade.backfill(storage: h.base, now: lookupEpoch.addingTimeInterval(200))
        #expect(demoted == 1, "\(backend): the backfill finds the other-spelling source and demotes the fact")
        let after = try await lookupRows(h.base, "kg_facts", "id", [fact])
        #expect(lookupBits(after.first?["adjectiveBitmap"]) & 63 != Int64(RowState.accepted.rawValue),
                "\(backend): the fact is no longer accepted")
    }

    /// Deleting a source's canonical values finds the facts stored with the other spelling of the source.
    @Test("delete_for_source_finds_other_spelling_fact_refs", arguments: backends)
    func delete_for_source_finds_other_spelling_fact_refs(_ backend: String) async throws {
        let h = try await lookupHarness(backend)
        // The canonical-values table is a side schema, opened on its own as its tests do.
        try await h.base.open(schema: FactCanonicalValueStore.schemaDeclaration)
        let fact = TestStorage.tid("canonical-fact")
        try await h.store.addKGFact(KGFact(id: fact, subject: "s", predicate: "p", object: "o",
                                           sourceDrawerID: vectorLower, filedAt: lookupEpoch))
        _ = try await h.base.rowStore.insert(table: "kg_fact_canonical_values", values: [
            "fact_id": .text(fact), "catalog_id": .text("catalog"), "shape_id": .text("shape"),
            "value_type": .text("text"), "normalized_value": .text("value"),
            "payload_version": .int(1), "canonical_payload": .json(Data("{}".utf8)),
        ])
        try await FactCanonicalValueStore.deleteForSource(vectorUpper, rowStore: h.base.rowStore)
        let left = try await lookupRows(h.base, "kg_fact_canonical_values", "fact_id", [fact])
        #expect(left.isEmpty, "\(backend): the canonical values of the other-spelling source are deleted")
    }
}

/// The estate-backed harness alone, for tests that need only the DrawerStore.
private func lookupEstateHarness(_ backend: String) async throws -> LookupHarness {
    try await lookupEstateFixture(backend).harness
}

/// An active association between two drawer endpoints.
private func lookupAssociation(_ id: String, source: String, target: String) -> Association {
    Association(id: id, sourceWing: "Wing", sourceRoom: "Room", sourceDrawerId: source,
                targetWing: "Wing", targetRoom: "Room", targetDrawerId: target,
                label: "relates", latticeAnchor: .udc("547"), addedBy: "test", filedAt: lookupEpoch)
}
