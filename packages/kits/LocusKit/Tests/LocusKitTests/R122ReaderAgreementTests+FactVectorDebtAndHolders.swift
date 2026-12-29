import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

// Fact vector debt and retired holders follow the reading, part of R122ReaderAgreementTests.
extension R122ReaderAgreementTests {

    // MARK: - Fact vector debt and retired holders follow the reading

    @Test("state raw r: debt admits a bit-14-clear fact iff r is 0-3, and holders admit a bit-14-set fact iff r is not 0-3",
          arguments: R122ReaderAgreementTests.liveRaws)
    func factVectorDebtAndHoldersFollowTheReading(_ raw: Int64) async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let store = try await DrawerStore(storage: storage, now: filedAt)
        let owed = "r122-owed-\(raw)"
        let held = "r122-held-\(raw)"
        try await fileFact(store, storage: storage, id: owed, raw: raw)
        try await fileFact(store, storage: storage, id: held, raw: raw, indexed: true)
        let live = Self.isCurrentlyBelieved(raw)

        let debt = try await store.factVectorDebtBatch(limit: 10).map(\.id)
        #expect(debt.contains(owed) == live, "state raw \(raw): debt batch admitted=\(debt.contains(owed)), expected \(live)")
        #expect(try await store.countFactVectorDebt() == (live ? 1 : 0),
                "state raw \(raw): countFactVectorDebt")
        let holders = try await store.retiredFactVectorHolders(limit: 10)
        #expect(holders.contains(held) == !live,
                "state raw \(raw): holder page admitted=\(holders.contains(held)), expected \(!live)")
        #expect(try await store.countRetiredFactVectorHolders() == (live ? 0 : 1),
                "state raw \(raw): countRetiredFactVectorHolders")
    }

    @Test("holder paging: the page merges the undeclared, cluster-B and cluster-C reads and walks each holder once")
    func holderPageWalksBothReads() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let store = try await DrawerStore(storage: storage, now: filedAt)
        let holders: [(id: String, raw: Int64)] = [
            ("r122-h-a", 4), ("r122-h-b", 16), ("r122-h-c", 15), ("r122-h-d", 32), ("r122-h-e", 33),
        ]
        for holder in holders {
            try await fileFact(store, storage: storage, id: holder.id, raw: holder.raw, indexed: true)
        }
        // A live fact that holds vectors is not a holder.
        try await fileFact(store, storage: storage, id: "r122-h-live", raw: 0, indexed: true)

        var walked: [String] = []
        var cursor: String? = nil
        for _ in 0..<(holders.count + 1) {
            let page = try await store.retiredFactVectorHolders(limit: 2, afterFactID: cursor)
            guard let last = page.last else { break }
            walked += page
            cursor = last
        }
        #expect(walked == holders.map(\.id), "holder pages walked \(walked)")
        #expect(try await store.countRetiredFactVectorHolders() == holders.count,
                "countRetiredFactVectorHolders")
    }
}
