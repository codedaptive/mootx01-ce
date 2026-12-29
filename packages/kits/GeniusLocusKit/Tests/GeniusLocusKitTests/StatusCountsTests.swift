// StatusCountsTests.swift
//
// The estate-status counts (`countStatusDrawers(in:)`,
// `countStatusKGFacts(in:)`) are COUNT queries: with every query of the
// `drawers` table faulted they still answer, and with the fault disarmed they
// equal the counts the status took from loaded rows. Twin of Rust
// `status_counts_tests.rs`.

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitTestSupport
import SubstrateTypes
@testable import GeniusLocusKit

@Suite("Estate-status counts never load a drawer row")
struct StatusCountsTests {
    private static let now = Date(timeIntervalSince1970: 1_790_000_000)

    @Test("drawer and fact counts answer with the drawers query faulted, and match the loaded-row counts")
    func countsAreQueries() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "status-counts-owner")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.now)
        let cell = FaultCell(table: "drawers")
        let handle = try await kit.open(storage: FaultingStorage(wrapping: storage, cell: cell), owner: owner, now: Self.now)

        func frame(_ content: String, sensitivity: AdjectiveSensitivity = .normal, subject: String? = nil) -> CaptureFrame {
            CaptureFrame(content: content, channel: .typed, room: "status-counts", latticeAnchor: .udc("000"),
                         addedBy: "status-counts-tests", embeddingModelID: "test-model-v1",
                         sensitivity: sensitivity, subject: subject)
        }
        let source = try await kit.capture(handle, frame("a visible drawer with a subject", subject: "a subject"), now: Self.now)
        _ = try await kit.capture(handle, frame("a visible drawer without one"), now: Self.now.addingTimeInterval(1))
        _ = try await kit.capture(handle, frame("a restricted drawer", sensitivity: .restricted), now: Self.now.addingTimeInterval(2))
        _ = try await kit.capture(handle, frame("a secret drawer", sensitivity: .secret, subject: "hidden"), now: Self.now.addingTimeInterval(3))
        _ = try await kit.captureKGFact(handle, subject: "Status", predicate: "counts", object: "facts",
                                        sourceDrawerID: source.id, now: Self.now)

        // The counts the status took from loaded rows, before this change.
        let drawers = try await kit.allDrawers(in: handle)
        let visible = drawers.filter { $0.tombstonedAt == nil && $0.adjectiveSensitivity.isBulkExportable }
        let active = visible.filter { RowState.cluster(ofRawState: UInt8($0.adjectiveBitmap & 0x3F)) == .some(.a) }
        let eligible = visible.filter { !$0.content.isEmpty }
        let loaded = DrawerStatusCounts(active: active.count, subjectEligible: eligible.count,
                                        subjectBearing: eligible.filter { $0.subject != nil }.count)
        let loadedFacts = try await kit.recallKGFacts(handle)
        #expect(loaded == DrawerStatusCounts(active: 2, subjectEligible: 2, subjectBearing: 1))
        #expect(try await kit.countStatusDrawers(in: handle) == loaded)
        #expect(try await kit.countStatusKGFacts(in: handle) == KGFactStatusCounts(active: loadedFacts.count))

        // Every read of a drawer row now throws; the counts still answer.
        cell.arm(StorageError.backendUnavailable(reason: "INJECTED_FAULT"))
        await #expect(throws: (any Error).self) { _ = try await kit.allDrawers(in: handle) }
        #expect(try await kit.countStatusDrawers(in: handle) == loaded)
        #expect(try await kit.countStatusKGFacts(in: handle).active == loadedFacts.count)
        cell.disarm()
    }
}
