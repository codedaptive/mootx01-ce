import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import LocusKit

/// State-transition coverage for the legal-transition table
/// (spec § 6.2) and the `DrawerStore.mutateState` write path
/// (spec § 6.1 cluster topology + I-2 audit atomicity).
///
/// The validator tests are pure-function — they exercise
/// `DrawerStateValidator.validate` directly with no SQLite. The
/// `mutateState` tests stand up a fresh temp database per test
/// so the suite can run in parallel without cross-contamination,
/// mirroring `BitmapAuditTests`'s fixture shape.
///
/// The state enum is `State` in `Adjectives.swift`; the validator takes that type.
@Suite("StateTransitionTests", .scratchDirectory)
struct StateTransitionTests {

    // MARK: - Fixture helpers (SQLite tests only)

    func t(_ epoch: TimeInterval) -> Date {
        Date(timeIntervalSince1970: epoch)
    }

    func makeTempURL() -> URL {
        let name = "locuskit-state-transition-test-\(UUID().uuidString).sqlite"
        return TestScratch.directory
            .appendingPathComponent(name)
    }

    // Row identity is a UUID: fixtures use
    // real UUIDs, matching the contract any synced estate already requires.
    static let idD1 = "11111111-1111-4111-8111-111111111111"
    static let idD2 = "22222222-2222-4222-8222-222222222222"
    static let idD3 = "33333333-3333-4333-8333-333333333333"
    static let idD4 = "44444444-4444-4444-8444-444444444444"
    static let idAbsent = "99999999-9999-4999-8999-999999999999"

    /// Count audit-log events for a drawer row. The gate appends AuditEvents,
    /// which are the record of state changes; the count is the length of `storage.auditLog.eventsForRow`.
    func auditEventCount(_ store: DrawerStore, _ id: String) async throws -> Int {
        let uuid = UUID(uuidString: id)!
        return try await store.auditEventCountForRow(uuid)
    }

    func sampleDrawer(
        id: String = idD1,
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
}
