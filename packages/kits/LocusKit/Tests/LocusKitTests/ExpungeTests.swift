import Foundation
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing
@testable import LocusKit

/// Expunge verb coverage (cookbook §10.5 and §9.5.1). Two layers under test:
///
///   1. `DrawerStore.expungeGated` — the gated storage-layer body.
///      Tombstones the state through `AuditGate.admit` with TWO
///      FieldWrites (state slot → 33, flags slot → preserve 24-25 |
///      set bit 26), zeros the content blob, stamps `tombstonedAt`,
///      and appends one sealed audit event in a single transaction.
///   2. `Estate.expunge` — the verb wrapper. Confirmation gate,
///      drawerNotFound, forwards to `DrawerStore.expungeGated`.
///
/// Not covered here:
///   - Cross-kit RAG vector delete (GeniusLocusKit)
///   - Estate-level `expunge_allowed` toggle and immutability
///   - Dreaming-pass worklist drainer that clears bit 26
///   - Aggregates, which §9.5.1 exempts from expunge (these fixtures have
///     no roll-up state to check)
@Suite("ExpungeTests", .scratchDirectory)
struct ExpungeTests {

    // MARK: - Fixture helpers

    func t(_ epoch: TimeInterval) -> Date {
        Date(timeIntervalSince1970: epoch)
    }

    func makeTempURL() -> URL {
        let name = "locuskit-expunge-test-\(UUID().uuidString).sqlite"
        return TestScratch.directory
            .appendingPathComponent(name)
    }

    func makeEstate() async throws -> (Estate, URL) {
        let url = makeTempURL()
        let estate = try await Estate.create(
            storage: TestStorage.sqlite(url),
            owner: OwnerCredentials(ownerIdentifier: "test-owner"),
            now: TestInstant.now
        )
        return (estate, url)
    }

    static let idActive    = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa"
    static let idAccepted  = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb"
    static let idAbsent    = "cccccccc-cccc-4ccc-8ccc-cccccccccccc"

    func sampleDrawer(
        id: String = idActive,
        adjectiveBitmap: Int64 = 0
    ) -> Drawer {
        Drawer(
            id: id,
            content: "content-\(id)",
            parentNodeId: "test-parent",
            addedBy: "bilby",
            filedAt: t(1_700_000_000),
            embeddingModelID: "minilm-v6",
            adjectiveBitmap: adjectiveBitmap,
            operationalBitmap: 0
        )
    }

    func auditEventCount(_ store: DrawerStore, _ id: String) async throws -> Int {
        let uuid = UUID(uuidString: id)!
        return try await store.auditEventCountForRow(uuid)
    }
}
