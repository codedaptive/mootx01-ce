// P11FactEnumerationTests+CursorBinding.swift
// The cursor-binding and snapshot-expiry test of P11FactEnumerationTests.

import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import LocusKit

extension P11FactEnumerationTests {

    @Test("fact pagination is stable, filter-bound, and expires on a changed snapshot")
    func cursorBindingAndSnapshotExpiry() async throws {
        let seeded = try await seedEstate()
        let query = FactQuery(catalogID: "fact-shapes-development-v1",
            predicateIDs: ["birthday_on", "works_at", "has_role"],
            sourceStates: [.current, .superseded], assertionKinds: [.asserted],
            polarities: [.positive], modalities: [.factual, .quoted], limit: 2)
        let first = try await seeded.estate.queryFacts(query)
        let cursor = try #require(first.nextCursor)
        let second = try await seeded.estate.queryFacts(FactQuery(catalogID: query.catalogID,
            predicateIDs: query.predicateIDs, sourceStates: query.sourceStates,
            assertionKinds: query.assertionKinds, polarities: query.polarities,
            modalities: query.modalities, limit: query.limit, cursor: cursor))
        let firstKeys = first.facts.map { ($0.source.sourceID, $0.fact.id) }
        let secondKeys = second.facts.map { ($0.source.sourceID, $0.fact.id) }
        #expect(firstKeys.last.map { $0.0 < secondKeys[0].0 ||
            ($0.0 == secondKeys[0].0 && $0.1 < secondKeys[0].1) } == true)
        #expect(Set(first.facts.map { $0.fact.id }).isDisjoint(with: Set(second.facts.map { $0.fact.id })))

        do {
            _ = try await seeded.estate.queryFacts(FactQuery(catalogID: query.catalogID,
                predicateIDs: query.predicateIDs, sourceStates: [.current],
                assertionKinds: query.assertionKinds, polarities: query.polarities,
                modalities: query.modalities, limit: query.limit, cursor: cursor))
            Issue.record("a cursor must not be reused with another filter")
        } catch FactQueryError.invalidCursor { }

        let sourceID = try #require(seeded.sourceIDs["work-current"])
        let source = try #require(try await seeded.estate._peekDrawer(id: sourceID))
        let fact = KGFact(id: "p11-work-role-late", subject: "Jacke", predicate: "has_role",
            object: "designer", sourceDrawerID: source.id, evidenceQuote: source.content,
            evidenceStart: 0, evidenceEnd: source.content.unicodeScalars.count,
            evidenceStartUTF8Byte: 0, evidenceEndUTF8Byte: source.content.utf8.count,
            sourceDigest: Self.digest(source.content), filedAt: Date(timeIntervalSince1970: 1_800_000_100))
        try await seeded.estate.store.addKGFact(fact)
        try await FactCanonicalValueStore.insert(KGFactCanonicalValue(
            catalogID: "fact-shapes-development-v1",
            catalogDigest: "900f625b178df6bdc6268a4fc066ab50ef2ff6d6acc69ec19e95ded1b4f989ec",
            shapeID: "work", predicateID: "has_role", valueType: .text,
            normalizedValue: "designer", temporalPrecision: nil, assertionKind: .asserted,
            polarity: .positive, modality: .factual, attribution: nil, payloadVersion: 1),
            factID: fact.id, rowStore: seeded.estate.store.storage.rowStore)
        do {
            _ = try await seeded.estate.queryFacts(FactQuery(catalogID: query.catalogID,
                predicateIDs: query.predicateIDs, sourceStates: query.sourceStates,
                assertionKinds: query.assertionKinds, polarities: query.polarities,
                modalities: query.modalities, limit: query.limit, cursor: cursor))
            Issue.record("a cursor must expire when the fact snapshot changes")
        } catch FactQueryError.cursorExpired { }
    }
}
