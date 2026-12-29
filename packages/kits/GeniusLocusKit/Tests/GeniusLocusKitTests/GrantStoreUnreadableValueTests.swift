import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitTestSupport
@testable import GeniusLocusKit

/// The grant read rule on a backend that refuses an unreadable value
/// (GENIUSLOCUSKIT_SPEC I-9a). Swift PostgreSQL, like SQLite in both ports
/// and Rust PostgreSQL, raises `corruptStoredValue` when a stored value does
/// not decode as its declared type (PERSISTENCEKIT_SPEC I-3a), so a
/// `revoked_at` it cannot read never comes back as NULL, which is a live
/// grant. The grant store treats that error as it treats any read failure:
/// `get`, `active` and `expired` throw it, so no caller sees a live grant.
///
/// The faulting decorator raises the exact error the PostgreSQL reader
/// raises on the `grants` query; the live reader itself is gated in
/// PersistenceKit (`PostgreSQLStrictReadTests`). Rust twin:
/// `grant_store_postgres_live::grant_unreadable_revoked_at_raises_on_postgres`.
@Suite("Grant store: an unreadable stored value is a read failure, never live")
struct GrantStoreUnreadableValueTests {

    private static let unreadable = StorageError.corruptStoredValue(
        table: "grants", column: "revoked_at",
        storedText: "postgres read failed: typeMismatch decoding server type TEXT as timestamp")

    private func armedStore() async throws -> GrantStore {
        let inner = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let cell = FaultCell(table: "grants")
        let store = try await GrantStore(storage: FaultingStorage(wrapping: inner, cell: cell))
        cell.arm(Self.unreadable)
        return store
    }

    @Test func getThrowsTheReadErrorAndNeverReturnsALiveGrant() async throws {
        let store = try await armedStore()
        await #expect(throws: Self.unreadable) { _ = try await store.get(id: UUID()) }
    }

    @Test func activeAndExpiredThrowTheReadError() async throws {
        let store = try await armedStore()
        await #expect(throws: Self.unreadable) { _ = try await store.active() }
        await #expect(throws: Self.unreadable) { _ = try await store.expired(before: Date(timeIntervalSince1970: 0)) }
    }
}
