import Foundation
import SubstrateTypes
import SQLite3
import Testing
@testable import LocusKit
// DO NOT REIMPLEMENT SUBSTRATE MATH: the primitives are conformance-gated across ports,
// so a local copy drifts. See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
import SubstrateLib

/// Bitmap audit coverage — schema shape, round-trip for `mutateAdjective`
/// and `mutateOperational`, atomic rollback on missing drawer, optional
/// reason behavior, and cross-column isolation in the audit-event log.
/// Mirrors `ProvenanceTests`'s structure: each test stands up a fresh
/// temp-directory database so the suite runs in parallel without
/// cross-contamination.
///
/// Per spec I-2 and § 8.4, the audit-event log is the append-only,
/// cross-noun, cross-column record of every Int64 bitmap mutation
/// in the LocusKit schema. Each AuditEvent captures the genesis or
/// mutation event for the changed column.
@Suite("BitmapAuditTests", .scratchDirectory)
struct BitmapAuditTests {

    // MARK: - Test fixture helpers

    func t(_ epoch: TimeInterval) -> Date {
        Date(timeIntervalSince1970: epoch)
    }

    func makeTempURL() -> URL {
        let name = "locuskit-bitmap-audit-test-\(UUID().uuidString).sqlite"
        return TestScratch.directory
            .appendingPathComponent(name)
    }

    func sampleDrawer(
        id: String = "11111111-1111-4111-8111-111111111111",
        adjectiveBitmap: Int64 = 0,
        operationalBitmap: Int64 = 0
    ) -> Drawer {
        Drawer(
            id: id,
            content: "content-\(id)",
            parentNodeId: "test-parent",
            addedBy: "bilby",
            filedAt: t(1_700_000_000),
            embeddingModelID: "minilm-v6",
            adjectiveBitmap: adjectiveBitmap,
            operationalBitmap: operationalBitmap
        )
    }

    private static let SQLITE_TRANSIENT_TEST = unsafeBitCast(-1, to: sqlite3_destructor_type.self)

    /// Audit-log events for a row, in append order. The audit_log table is the
    /// source of truth; there is no separate bitmap_audit table.
    func auditEvents(_ store: DrawerStore, _ id: String) async throws -> [AuditEvent] {
        try await store.auditEventsForRow(UUID(uuidString: id)!)
    }

    func auditEventCount(_ store: DrawerStore, _ id: String) async throws -> Int {
        try await store.auditEventCountForRow(UUID(uuidString: id)!)
    }
}
