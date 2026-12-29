import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

// The fact query reads the fact's own state and its source's, part of R122ReaderAgreementTests.
extension R122ReaderAgreementTests {

    // MARK: - The fact query reads the fact's own state and its source's

    @Test("fact state raw r: queryFacts returns the fact on a current source iff r is 0-3",
          arguments: R122ReaderAgreementTests.liveRaws)
    func queryReadsTheFactsOwnState(_ raw: Int64) async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let estate = try await Estate.create(storage: storage,
                                             owner: OwnerCredentials(ownerIdentifier: "r122-l2-owner"), now: filedAt)
        try await storage.open(schema: FactCanonicalValueStore.schemaDeclaration)
        let text = "R-122 fact state raw \(raw) is recorded."
        let source = try await captureActive(estate, content: text)
        let id = "r122-l2-fact-\(raw)"
        try await fileEnumerableFact(estate, storage: storage, id: id, sourceID: source.id,
                                     sourceText: text, factRaw: raw)

        let result = try await estate.queryFacts(FactQuery(catalogID: "fact-shapes-development-v1",
            predicateIDs: ["works_at"], limit: 16))
        let returned = result.facts.contains { $0.fact.id == id }
        #expect(returned == Self.isCurrentlyBelieved(raw),
                "fact state raw \(raw): returned=\(returned), expected \(Self.isCurrentlyBelieved(raw))")
    }

    @Test("source state raw r: queryFacts takes a fact whose source is at raw r iff r is 0-3 or 16 (superseded)",
          arguments: R122ReaderAgreementTests.liveRaws)
    func queryReadsTheSourcesState(_ raw: Int64) async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let estate = try await Estate.create(storage: storage,
                                             owner: OwnerCredentials(ownerIdentifier: "r122-l2s-owner"), now: filedAt)
        try await storage.open(schema: FactCanonicalValueStore.schemaDeclaration)
        let text = "R-122 source state raw \(raw) is recorded."
        let source = try await captureActive(estate, content: text)
        try await setField(source, shift: Shift.state, raw: raw, in: estate)
        let id = "r122-l2s-fact-\(raw)"
        try await fileEnumerableFact(estate, storage: storage, id: id, sourceID: source.id,
                                     sourceText: text, factRaw: 0)

        // Both source states are requested, so the only filter on the source is
        // its extraction-source reading.
        let result = try await estate.queryFacts(FactQuery(catalogID: "fact-shapes-development-v1",
            predicateIDs: ["works_at"], sourceStates: [.current, .superseded], limit: 16))
        let returned = result.facts.contains { $0.fact.id == id }
        let expected = Self.isCurrentlyBelieved(raw) || raw == 16
        #expect(returned == expected,
                "source state raw \(raw): returned=\(returned), expected \(expected)")
    }
}
