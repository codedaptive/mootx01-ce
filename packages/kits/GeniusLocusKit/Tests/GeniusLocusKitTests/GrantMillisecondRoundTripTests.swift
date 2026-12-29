import Testing
import Foundation
import CryptoKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
@testable import GeniusLocusKit

/// Grant signatures across a store round trip on a real backend (R-22).
/// Paired with the Rust `grant_millisecond_round_trip` tests.
///
/// Every backend keeps a grant's instants at millisecond precision
/// (PERSISTENCEKIT_SPEC I-3), so `issueGrant` signs the instants rounded to the
/// millisecond the store keeps (`Grant.storedInstant`). A grant issued at a
/// `now` with digits below the millisecond then verifies after it is read
/// back, and federation, which verifies the grant as read from the store,
/// accepts it.
@Suite("Grant millisecond round trip on SQLite (R-22)")
struct GrantMillisecondRoundTripTests {

    struct SQLiteEstate {
        let url: URL
        let storage: SQLiteStorage
        let handle: EstateHandle
    }

    /// An estate on a SQLite file, opened through GLK with an in-memory
    /// identity key store so no Keychain is touched.
    static func openSQLiteEstate(_ kit: GeniusLocusKit, owner: OwnerCredentials,
                                 keyStore: InMemoryEstateIdentityKeyStore) async throws -> SQLiteEstate {
        let url = FileManager.default.temporaryDirectory
            .appendingPathComponent("glk-grant-ms-\(UUID().uuidString).sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url)))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: keyStore, federate: true, now: fixedReferenceTime)
        return SQLiteEstate(url: url, storage: storage, handle: handle)
    }

    static func remove(_ estate: SQLiteEstate) {
        for suffix in ["", "-wal", "-shm"] {
            try? FileManager.default.removeItem(atPath: estate.url.path + suffix)
        }
    }

    /// Issue a grant through `issueGrant` at `now`, close the estate, reopen
    /// its SQLite file in a fresh storage and verify the stored grant's
    /// signature against the estate's registered public key.
    static func issuedGrantVerifiesAfterReopen(now: Date, custodyMode: CustodyMode = .handedOver,
                                               lifetime: GrantLifetime = .permanent) async throws -> Bool {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-grant-ms")
        let keyStore = InMemoryEstateIdentityKeyStore()
        let estate = try await openSQLiteEstate(kit, owner: owner, keyStore: keyStore)
        defer { remove(estate) }
        let issued = try await kit.issueGrant(estate.handle, GrantOptions(
            granteeEstateID: UUID(), scope: .wholeEstate, custodyMode: custodyMode,
            lifetime: lifetime, contentLevel: 0), now: now)
        try await kit.close(estate.handle)
        await estate.storage.close()

        let reader = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: estate.url)))
        let inspect = try await LocusKit.Estate.open(storage: reader, owner: owner, identityKeyStore: keyStore, now: now)
        let rawPublicKey = try #require(try await inspect.manifest.ed25519PublicKey)
        let publicKey = try Curve25519.Signing.PublicKey(rawRepresentation: rawPublicKey)
        try await inspect.close()
        let stored = try #require(try await GrantStore(storage: reader).get(id: issued.grant.id))
        await reader.close()
        return publicKey.isValidSignature(stored.grant.signature, for: stored.grant.signingPayload)
    }

    @Test("grant millisecond round trip: a grant issued on a whole millisecond verifies after a SQLite round trip")
    func grantMillisecondRoundTripAlignedInstantVerifies() async throws {
        let now = try #require(ISO8601.date(from: "2026-10-15T07:42:00.123Z"))
        #expect(try await Self.issuedGrantVerifiesAfterReopen(now: now),
                "a grant issued on a whole millisecond must verify after it is stored and read back")
    }

    @Test("grant millisecond round trip: a grant issued between milliseconds verifies after a SQLite round trip")
    func grantMillisecondRoundTripSubMillisecondInstantVerifies() async throws {
        // 0.4567 ms past 2026-10-15T07:42:00.123Z: the store keeps .123.
        let now = Date(timeIntervalSinceReferenceDate: 813_742_920.1234567)
        #expect(try await Self.issuedGrantVerifiesAfterReopen(now: now),
                "a grant issued between milliseconds must verify after it is stored and read back")
    }

    @Test("grant millisecond round trip: a time-aging grant with sub-millisecond start and until verifies after a SQLite round trip")
    func grantMillisecondRoundTripTimeAgingStartAndUntilVerify() async throws {
        // The decay start is stored in its own timestamp column and signed in
        // the custody token; `until` is signed in the lifetime token.
        let now = Date(timeIntervalSinceReferenceDate: 813_742_920.1234567)
        let policy = DecayPolicy(halfLifeSeconds: 3_600,
                                 startedAt: Date(timeIntervalSinceReferenceDate: 813_742_919.9876543),
                                 floor: 1)
        #expect(try await Self.issuedGrantVerifiesAfterReopen(
            now: now, custodyMode: .timeAging(policy),
            lifetime: .until(Date(timeIntervalSinceReferenceDate: 813_829_320.5554321))),
                "a time-aging grant whose start and until fall between milliseconds must verify after it is read back")
    }

    @Test("grant millisecond round trip: federation verifies a grant issued between milliseconds")
    func grantMillisecondRoundTripFederatedRecallVerifies() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-grant-ms-federation")
        let requester = try await Self.openSQLiteEstate(kit, owner: owner, keyStore: InMemoryEstateIdentityKeyStore())
        let source = try await Self.openSQLiteEstate(kit, owner: owner, keyStore: InMemoryEstateIdentityKeyStore())
        defer { Self.remove(requester); Self.remove(source) }
        let now = Date(timeIntervalSinceReferenceDate: 813_742_920.1234567)
        let issued = try await kit.issueGrant(source.handle, GrantOptions(
            granteeEstateID: requester.handle.estateUUID, scope: .wholeEstate, custodyMode: .handedOver,
            lifetime: .permanent, contentLevel: 0), now: now)

        // Federation reads the grant back from the source's SQLite store and
        // verifies its signature (CrossEstateFederation, step 4.5).
        let result = try await kit.federatedRecall(RecallFrame(filterChain: [.unconfirmed]),
                                                   from: source.handle, requestedBy: requester.handle,
                                                   now: now.addingTimeInterval(1))
        #expect(result.grant.id == issued.grant.id, "the grant issued between milliseconds authorizes the recall")
        try await kit.close(source.handle)
        try await kit.close(requester.handle)
    }
}
