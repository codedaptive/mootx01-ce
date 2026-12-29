import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

/// Reanchor verb coverage.
///
/// Two layers under test:
///
///   1. `DrawerStore.reanchorGated` — the gated storage-layer body.
///      Updates the placement columns (`room` and/or lattice anchor fields)
///      and appends one sealed audit event per `AuditGate.admit` with
///      `verb: .mutate`, a self-loop on each Cluster-A state (active,
///      pending, contested and accepted); other states are refused.
///      The row's three bitmaps are unchanged by the reanchor.
///
///   2. `Estate.reanchor` — the verb wrapper. Empty-input guard (both nil →
///      `invalidContent`), drawerNotFound, forwards to `DrawerStore.reanchorGated`.
///
/// Coverage:
///   - room and wing moves read back through resolveNodeNames
///   - reanchor to a new lattice updates the anchor
///   - empty reanchor → `invalidContent`
///   - non-existent rowID → `drawerNotFound`
///   - audit/provenance entry written (count increments)
///   - reanchored row's bitmaps otherwise unchanged
///
/// Date-precision note: this suite does not assert `Date` equality across
/// timestamp round-trips (nanosec vs ISO8601 ms differ).
@Suite("ReanchorTests", .scratchDirectory)
struct ReanchorTests {

    // MARK: - Fixture helpers

    func t(_ epoch: TimeInterval) -> Date {
        Date(timeIntervalSince1970: epoch)
    }

    func makeTempURL() -> URL {
        let name = "locuskit-reanchor-test-\(UUID().uuidString).sqlite"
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

    func captureOne(
        estate: Estate,
        room: String = "room-original",
        lattice: LatticeAnchor = LatticeAnchor.udc("000")
    ) async throws -> Drawer {
        let frame = CaptureFrame(
            content: "reanchor test content \(UUID().uuidString)",
            channel: .typed,
            room: room,
            latticeAnchor: lattice,
            addedBy: "reanchor-test-agent",
            embeddingModelID: "test-model-v1"
        )
        return try await estate.capture(frame, now: Date(timeIntervalSince1970: 1_700_000_000))
    }

    func auditEventCount(_ estate: Estate, _ id: String) async throws -> Int {
        let uuid = UUID(uuidString: id)!
        return try await estate.store.auditEventCountForRow(uuid)
    }

    static let idAbsent = "cccccccc-cccc-4ccc-8ccc-cccccccccccc"
}
