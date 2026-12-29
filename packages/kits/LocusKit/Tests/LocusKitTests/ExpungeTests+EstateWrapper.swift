import Foundation
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing
@testable import LocusKit

extension ExpungeTests {

    // MARK: - Estate.expunge wrapper

    @Test("Estate.expunge: confirmation=false throws before any storage interaction")
    func estateExpungeRequiresConfirmation() async throws {
        let (estate, _) = try await makeEstate()
        let frame = CaptureFrame(
            content: "test content",
            channel: .typed,
            room: "test-room",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "test-agent",
            embeddingModelID: "minilm-v6"
        )
        let drawer = try await estate.capture(frame, now: t(1_700_000_000))

        await #expect(throws: LocusKitError.self) {
            try await estate.expunge(rowID: drawer.id, reason: "", confirmation: false, now: TestInstant.now)
        }
        // Row unchanged — hit the store directly to verify state.
        let after = try await estate.store.getDrawer(id: drawer.id)
        #expect(after?.state == .active)
        #expect(after?.dreamingRecalcRequired == false)
        #expect(after?.content == "test content")
    }

    @Test("Estate.expunge: confirmation=true forwards through to the gated path")
    func estateExpungeForwardsToStore() async throws {
        let (estate, _) = try await makeEstate()
        let frame = CaptureFrame(
            content: "test content",
            channel: .typed,
            room: "test-room",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "test-agent",
            embeddingModelID: "minilm-v6"
        )
        let drawer = try await estate.capture(frame, now: t(1_700_000_000))

        let outcome = try await estate.expunge(
            rowID: drawer.id,
            reason: "operator request",
            confirmation: true,
            now: TestInstant.now
        )
        // A single-row lineage has no siblings to refuse:
        // the outcome must report a complete expunge (SPEC B-8b).
        #expect(outcome.refusedSiblingIDs.isEmpty)
        // The row is still readable through the unfiltered recall path,
        // but its state is now tombstoned with bit 26 set and content
        // zeroed. (Cluster-A filtering at the recall layer excludes
        // tombstoned rows; we go through the store directly to verify.)
        let after = try await estate.store.getDrawer(id: drawer.id)
        #expect(after?.state == .tombstoned)
        #expect(after?.dreamingRecalcRequired == true)
        #expect(after?.content == "")
    }

    @Test("Estate.expunge: non-existent row throws drawerNotFound")
    func estateExpungeRejectsAbsent() async throws {
        let (estate, _) = try await makeEstate()
        await #expect(throws: LocusKitError.self) {
            try await estate.expunge(rowID: Self.idAbsent, reason: "", confirmation: true, now: TestInstant.now)
        }
    }
}
