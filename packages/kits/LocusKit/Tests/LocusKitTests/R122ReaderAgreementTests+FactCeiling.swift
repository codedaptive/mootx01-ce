import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

// The fact ceiling reads an undeclared raw as secret, part of R122ReaderAgreementTests.
extension R122ReaderAgreementTests {

    // MARK: - The fact ceiling reads an undeclared raw as secret

    // slow: 64 cases, each an Estate.create on a fresh SQLite file (DrawerStore schema, manifest, container fingerprints, root node) plus the canonical-value schema, one capture, one fact filed and rewritten, one canonical value and two queryFacts calls.
    @Test("fact sensitivity raw r: queryFacts under maxFactSensitivity 16 returns the fact iff r is 0 or 16, and with no ceiling returns it for every r",
          arguments: R122ReaderAgreementTests.allRaws)
    func factCeilingReadsUndeclaredAsSecret(_ raw: Int64) async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let estate = try await Estate.create(storage: storage,
                                             owner: OwnerCredentials(ownerIdentifier: "r122-fact-owner"), now: filedAt)
        try await storage.open(schema: FactCanonicalValueStore.schemaDeclaration)

        // The source is an active drawer, and the digest is the one the enumeration checks.
        let text = "R-122 fact sensitivity raw \(raw) is recorded."
        let source = try await captureActive(estate, content: text)
        let digest = SHA256.hash(data: Data(text.utf8)).map { String(format: "%02x", $0) }.joined()
        // Fact state raw 0 (active), trust raw 0, and the sensitivity raw under test.
        let fact = KGFact(id: "r122-fact-\(raw)", subject: "ann-\(raw)", predicate: "works_at", object: "acme",
            sourceDrawerID: source.id, addedBy: "r122-fixture",
            evidenceQuote: text, evidenceStart: 0, evidenceEnd: text.unicodeScalars.count,
            evidenceStartUTF8Byte: 0, evidenceEndUTF8Byte: text.utf8.count, sourceDigest: digest,
            extractorProviderID: "fixture", extractorModelID: "fixture", extractorModelVersion: "1",
            extractionSchemaVersion: "r122-v1",
            adjectiveBitmap: 0, filedAt: filedAt)
        // addKGFact refuses an undeclared sensitivity raw at write time
        // (FactSourceRegrade.unfileableAccess), so the fact is filed with the
        // declared raw 0 and the raw under test is then written to the row, as the
        // drawer cases do. Only the reader sees the undeclared raw.
        try await estate.store.addKGFact(fact)
        _ = try await storage.rowStore.update(
            table: "kg_facts",
            values: ["adjectiveBitmap": .bitmap(raw << Shift.sensitivity)],
            where: .eq(Column(table: "kg_facts", name: "id"), .text(fact.id)))
        try await FactCanonicalValueStore.insert(KGFactCanonicalValue(
            catalogID: "fact-shapes-development-v1",
            catalogDigest: "900f625b178df6bdc6268a4fc066ab50ef2ff6d6acc69ec19e95ded1b4f989ec",
            shapeID: "work", predicateID: "works_at", valueType: .text, normalizedValue: "acme",
            temporalPrecision: nil, assertionKind: .asserted, polarity: .positive, modality: .factual,
            attribution: nil, payloadVersion: 1, templatePayload: nil),
            factID: fact.id, rowStore: storage.rowStore)

        // Control: with no ceiling the fact is enumerated for every raw. A failure
        // here means the fixture, not the ceiling, is wrong.
        let uncapped = try await estate.queryFacts(FactQuery(catalogID: "fact-shapes-development-v1",
            predicateIDs: ["works_at"], limit: 16))
        #expect(uncapped.facts.contains { $0.fact.id == fact.id },
                "fixture: fact sensitivity raw \(raw) is enumerated with no ceiling")

        let capped = try await estate.queryFacts(FactQuery(catalogID: "fact-shapes-development-v1",
            predicateIDs: ["works_at"], limit: 16, maxFactSensitivity: 16))
        let returned = capped.facts.contains { $0.fact.id == fact.id }
        let expected = raw == 0 || raw == 16
        #expect(returned == expected,
                "fact sensitivity raw \(raw): returned=\(returned) under ceiling 16, expected \(expected)")
    }
}
