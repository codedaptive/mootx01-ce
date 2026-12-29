import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension EstateIdentityCustodyTests {

    // MARK: - 7. The in-memory store refuses a second store

    /// Storing a second key for an estate that already has one throws
    /// `.identityKeyExists`, and the first bytes are kept.
    @Test("the in-memory key store refuses a second store for the same estate and keeps the first bytes")
    func inMemoryStoreRefusesSecondStoreForSameEstate() async throws {
        let store = InMemoryEstateIdentityKeyStore()
        let estateID = UUID()
        let first = Data(repeating: 0x11, count: 32)
        let second = Data(repeating: 0x22, count: 32)

        try store.storePrivateKey(first, forEstateID: estateID)
        let thrown = await thrownError {
            try store.storePrivateKey(second, forEstateID: estateID)
        }
        let typed = thrown as? EstateError
        #expect(
            typed == .identityKeyExists(estateID: estateID),
            "a second store for the same estate must throw .identityKeyExists"
        )
        #expect(
            String(describing: thrown) == "estate \(hyphenatedText(estateID)) already has a stored identity key",
            "the exists description text must match the contract"
        )
        #expect(
            store._storedPrivateKey(forEstateID: estateID) == first,
            "the refused store must keep the first bytes"
        )
    }
}
