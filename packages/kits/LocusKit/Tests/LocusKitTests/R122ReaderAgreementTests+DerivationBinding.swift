import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

// The derivation binding reads its source as an extraction source, part of R122ReaderAgreementTests.
extension R122ReaderAgreementTests {

    // MARK: - The derivation binding reads its source as an extraction source

    @Test("source state raw r: a bound fact stays visible iff its source is an extraction source (r is 0-3 or 16)",
          arguments: R122ReaderAgreementTests.liveRaws)
    func boundFactFollowsTheSourceReading(_ raw: Int64) async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let estate = try await Estate.create(storage: storage,
                                             owner: OwnerCredentials(ownerIdentifier: "r122-l6-owner"), now: filedAt)
        try await storage.open(schema: FactDerivationBindingStore.schemaDeclaration)
        // The acceptance table is owned by GeniusLocusKit; this fixture declares
        // only the columns the binding read consults.
        try await storage.open(schema: SchemaDeclaration(kitID: "r122-derivation-fixture", version: 1, tables: [
            TableDeclaration(name: "derivation_acceptance",
                             columns: [.text("work_key_digest"), .text("result_id"), .text("source_revision_digest")],
                             primaryKey: ["work_key_digest"]),
        ], indices: []))

        let text = "R-122 source state raw \(raw) is recorded."
        let source = try await captureActive(estate, content: text)
        let fact = KGFact(id: "r122-l6-fact-\(raw)", subject: "ann", predicate: "works_at", object: "acme",
                          sourceDrawerID: source.id, sourceDigest: FactDerivationBindingStore.digest(text),
                          filedAt: filedAt)
        try await estate.store.addKGFact(fact)
        let context = FactDerivationPublicationContext(
            resultID: "r122-result-\(raw)", workKeyDigest: "r122-work-\(raw)",
            sourceRevisionDigest: "r122-revision-\(raw)", expectedContentKind: source.contentKind.rawValue)
        try await FactDerivationBindingStore.publish(
            context: context, facts: [fact],
            source: FactDerivationSourceGuard(sourceID: source.id, content: text,
                                              contentKind: source.contentKind.rawValue,
                                              adjectiveBitmap: 0, provenance: 0),
            rowStore: storage.rowStore)
        _ = try await storage.rowStore.insert(table: "derivation_acceptance", values: [
            "work_key_digest": .text(context.workKeyDigest),
            "result_id": .text(context.resultID),
            "source_revision_digest": .text(context.sourceRevisionDigest),
        ])
        try await setField(source, shift: Shift.state, raw: raw, in: estate)

        let visible = try await estate.store.filterAcceptedFactDerivations([fact])
        let expected = Self.isCurrentlyBelieved(raw) || raw == 16
        #expect(visible.map(\.id).contains(fact.id) == expected,
                "source state raw \(raw): bound fact visible=\(visible.map(\.id).contains(fact.id)), expected \(expected)")
    }
}
