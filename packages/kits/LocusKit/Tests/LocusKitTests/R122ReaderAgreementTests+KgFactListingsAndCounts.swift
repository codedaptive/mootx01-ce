import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

// Kg-fact listings and counts admit only cluster-A facts, part of R122ReaderAgreementTests.
extension R122ReaderAgreementTests {

    // MARK: - Kg-fact listings and counts admit only cluster-A facts

    @Test("state raw r: allKGFacts, kgFacts(forDrawerID:), kgFacts(subjectEq:) and countStatusKGFacts admit the fact iff r is 0-3",
          arguments: R122ReaderAgreementTests.liveRaws)
    func factListingsAndCountsAdmitOnlyCurrentlyBelieved(_ raw: Int64) async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let store = try await DrawerStore(storage: storage, now: filedAt)
        let id = "r122-listing-\(raw)"
        let source = "r122-source-\(raw)"
        try await fileFact(store, storage: storage, id: id, raw: raw, sourceDrawerID: source)
        let expected = Self.isCurrentlyBelieved(raw)

        let all = try await store.allKGFacts().map(\.id)
        #expect(all.contains(id) == expected, "state raw \(raw): allKGFacts admitted=\(all.contains(id)), expected \(expected)")
        let forDrawer = try await store.kgFacts(forDrawerID: source).map(\.id)
        #expect(forDrawer.contains(id) == expected,
                "state raw \(raw): kgFacts(forDrawerID:) admitted=\(forDrawer.contains(id)), expected \(expected)")
        let bySubject = try await store.kgFacts(subjectEq: "s-\(id)").map(\.id)
        #expect(bySubject.contains(id) == expected,
                "state raw \(raw): kgFacts(subjectEq:) admitted=\(bySubject.contains(id)), expected \(expected)")
        let counts = try await store.countStatusKGFacts()
        #expect(counts.active == (expected ? 1 : 0),
                "state raw \(raw): countStatusKGFacts.active \(counts.active), expected \(expected ? 1 : 0)")
    }
}
