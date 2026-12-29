import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

/// The grant revocation read rule (GENIUSLOCUSKIT_SPEC § grant revocation
/// read): a stored `revoked_at` reads through PersistenceKit's `ISO8601`,
/// and any non-NULL value that does not read as a date reads as revoked at
/// `GrantStore.unreadableRevocationInstant`. Only a NULL or absent value
/// reads as live. Rust twin: `grant_store::revoked_at_read_tests`.
@Suite("Grant revoked_at read: ISO8601 first, fail closed")
struct GrantRevokedAtReadTests {

    /// Open an estate, issue one seed grant so the kit builds its GrantStore,
    /// and return the store plus the storage the rows are injected into.
    private func openStore() async throws -> (GrantStore, InMemoryStorage) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-revoked-at-read")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, federate: true, now: fixedReferenceTime)
        _ = try await kit.issueGrant(handle, GrantOptions(
            granteeEstateID: UUID(), scope: .wholeEstate,
            custodyMode: .mediated, lifetime: .permanent), now: fixedReferenceTime)
        let store = try #require(await kit.grantStore(for: handle))
        return (store, storage)
    }

    /// Write a well-formed grant row with the given `revoked_at` (omitted when
    /// `nil`) straight to the row store, bypassing `GrantStore.revoke`, and
    /// read it back through `GrantStore.get(id:)`.
    private func readBack(revokedAt: TypedValue?) async throws -> StoredGrant {
        let (store, storage) = try await openStore()
        let id = UUID()
        var values: [String: TypedValue] = [
            "id": .text(id.uuidString),
            "grantee_id": .text(UUID().uuidString),
            "scope_json": .text(#"{"type":"wholeEstate"}"#),
            "content_level": .int(0),
            "custody_mode": .text("mediated"),
            "lifetime_json": .text(#"{"type":"permanent"}"#),
            "reshare": .text("none"),
            "inference_budget": .float(1.0),
            "issued_at": .text("2026-06-01T00:00:00.000Z"),
            "signature": .blob(Data()),
        ]
        if let revokedAt { values["revoked_at"] = revokedAt }
        _ = try await storage.rowStore.upsert(
            table: "grants", values: values, conflictColumns: ["id"])
        return try #require(try await store.get(id: id))
    }

    /// 2026-06-01T00:00:00.123Z as a Date.
    private let revokedInstant = Date(timeIntervalSince1970: 1_780_272_000.123)

    @Test func canonicalTextWithMillisecondsReadsAsRevokedAtThatInstant() async throws {
        let stored = try await readBack(revokedAt: .text("2026-06-01T00:00:00.123Z"))
        let revokedAt = try #require(stored.revokedAt, "canonical text must read as revoked")
        #expect(ISO8601.epochMilliseconds(from: revokedAt) == 1_780_272_000_123)
    }

    @Test func wholeSecondTextReadsAsRevokedAtThatInstant() async throws {
        let stored = try await readBack(revokedAt: .text("2026-06-01T00:00:00Z"))
        let revokedAt = try #require(stored.revokedAt)
        #expect(ISO8601.epochMilliseconds(from: revokedAt) == 1_780_272_000_000)
    }

    @Test func nativeTimestampReadsAsRevokedAtThatInstant() async throws {
        let stored = try await readBack(revokedAt: .timestamp(revokedInstant))
        #expect(stored.revokedAt == revokedInstant)
    }

    @Test(arguments: [
        TypedValue.text("not-a-date"),
        .text(""),
        .text("2026-13-01T00:00:00.000Z"),
        .int(1_780_272_000),
        .blob(Data([0x01])),
    ])
    func unreadableValueReadsAsRevoked(_ value: TypedValue) async throws {
        let stored = try await readBack(revokedAt: value)
        #expect(stored.revokedAt == GrantStore.unreadableRevocationInstant,
                "a revoked_at that reads as no date must read as revoked, never live")
    }

    @Test func nullReadsAsLive() async throws {
        let stored = try await readBack(revokedAt: .null)
        #expect(stored.revokedAt == nil)
    }

    @Test func absentReadsAsLive() async throws {
        let stored = try await readBack(revokedAt: nil)
        #expect(stored.revokedAt == nil)
    }

    /// The sentinel is the PersistenceKit write floor, 0001-01-01T00:00:00.000Z,
    /// so it sorts before every instant either port can store.
    @Test func unreadableRevocationInstantIsTheWriteFloor() {
        #expect(ISO8601.string(from: GrantStore.unreadableRevocationInstant)
                == "0001-01-01T00:00:00.000Z")
    }
}
