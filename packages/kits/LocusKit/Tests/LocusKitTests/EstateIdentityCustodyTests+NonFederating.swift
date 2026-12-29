import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension EstateIdentityCustodyTests {

    // MARK: - 5. Non-federating and frozen opens never touch the store

    /// A non-federating open and a frozen federating open each succeed without a
    /// single call into a key store that refuses every call. Signing on the
    /// non-federating estate throws `.notFederating` and still makes no call.
    @Test("a non-federating or frozen open never touches the identity key store")
    func nonFederatingOpenNeverTouchesFailingStore() async throws {
        let failing = FailingCountingIdentityKeyStore()

        // Non-federating open over in-memory storage.
        let storage = makeStorage()
        let created = try await Estate.create(storage: storage, owner: testOwner, now: TestInstant.now)
        let estateID = await created.estateUUID
        let plain = try await Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: failing,
            federate: false,
            now: TestInstant.now
        )
        #expect(failing.callCount == 0, "a non-federating open must make no key store call")

        let plainThrown = await thrownError { try await plain.signingKey() }
        let plainTyped = plainThrown as? EstateError
        #expect(
            plainTyped == .identityKeyUnavailable(estateID: estateID, reason: .notFederating),
            "signing on a non-federating estate must throw .notFederating"
        )
        #expect(
            String(describing: plainThrown) == "estate \(hyphenatedText(estateID)) was opened without federation; it has no signing identity",
            "the notFederating description text must match the contract"
        )
        #expect(failing.callCount == 0, "signing on a non-federating estate must not reach the key store")

        // Frozen federating open over SQLite; the fingerprint store is in-memory.
        let url = TestStorage.tempURL()
        let sqlite = TestStorage.sqlite(url)
        _ = try await Estate.create(storage: sqlite, owner: testOwner, now: TestInstant.now)
        let fingerprints = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await Estate.open(
            storage: sqlite,
            owner: testOwner,
            identityKeyStore: failing,
            federate: true,
            frozen: true,
            fingerprintStorage: fingerprints,
            now: TestInstant.now
        )
        #expect(failing.callCount == 0, "a frozen open must make no key store call, even when federating")
    }
}

/// Identity key store that refuses every call and counts them. A non-federating
/// or frozen open that touches it fails the test by changing `callCount`.
private final class FailingCountingIdentityKeyStore: EstateIdentityKeyStore, @unchecked Sendable {

    /// The injected refusal.
    struct Refused: Error {}

    /// `NSLock` serialises the counter; it is never held across a suspension point.
    private let lock = NSLock()
    private var calls = 0

    var callCount: Int {
        lock.withLock { calls }
    }

    private func refuse() -> Refused {
        lock.withLock { calls += 1 }
        return Refused()
    }

    func loadPrivateKey(forEstateID estateID: UUID) throws -> Data? {
        throw refuse()
    }

    func storePrivateKey(_ keyData: Data, forEstateID estateID: UUID) throws {
        throw refuse()
    }

    func deletePrivateKey(forEstateID estateID: UUID) throws {
        throw refuse()
    }
}
