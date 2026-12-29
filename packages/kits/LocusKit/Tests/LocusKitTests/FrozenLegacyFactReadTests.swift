import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

@Suite("Frozen legacy fact reads", .scratchDirectory)
struct FrozenLegacyFactReadTests {
    /// A fact written by a mutable estate remains readable after a frozen SQLite reopen.
    @Test
    func frozenOpenReadsLegacyFact() async throws {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        let owner = OwnerCredentials(ownerIdentifier: "frozen-legacy-fact")
        let live = try await Estate.create(storage: storage, owner: owner, now: TestInstant.now)
        let fact = KGFact(id: "legacy-fact", subject: "s", predicate: "p", object: "o",
                          sourceDrawerID: "", filedAt: Date(timeIntervalSince1970: 1_700_000_000))
        try await live.store.addKGFact(fact)
        await storage.close()

        let reopenedStorage = TestStorage.sqlite(url)
        let fingerprints = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let frozen = try await Estate.open(storage: reopenedStorage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), federate: true, frozen: true,
            fingerprintStorage: fingerprints, now: TestInstant.now)
        #expect(try await frozen.store.allKGFacts().map(\.id).contains(fact.id))
        await reopenedStorage.close()
    }
}
