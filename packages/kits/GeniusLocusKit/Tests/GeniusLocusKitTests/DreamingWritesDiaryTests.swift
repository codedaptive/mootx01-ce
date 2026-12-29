import Foundation
import GeniusLocusKitTestSupport
import PersistenceKit
import PersistenceKitInMemory
import Testing

@testable import GeniusLocusKit
@testable import LocusKit

@Suite("Dreaming diary writes")
struct DreamingWritesDiaryTests {
    @Test("whole diary entries preserve fields and lifecycle", arguments: [false, true])
    func addDiaryEntryPreservesFieldsAndLifecycle(quiesced: Bool) async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage), storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "diary"),
            params: EstateProvisionParams(estateName: "Diary", kind: .glk, zoomWindowLow: 1,
                zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork", syncMode: .none),
            embeddingModels: [.deterministic], now: fixedReferenceTime)
        let model = quiesced ? "" : "model-v1"
        let entry = DiaryEntry(id: "maintenance-1773500966535-0", agentName: "maintenance-daemon",
            entry: "cycle complete", topic: "maintenance", wing: "custom-wing", room: "custom-room",
            filedAt: Date(timeIntervalSince1970: 1_773_500_966), embeddingModelID: model,
            tombstonedAt: nil, removedByBatch: "batch-1", operationalBitmap: 16,
            reward: 0.75, rewardProvenance: "user-rating")
        if quiesced { try await kit.quiesce(handle) }
        try await kit.addDiaryEntry(in: handle, entry, now: fixedReferenceTime)
        let stored = try #require(try await kit.readDiaryEntries(
            in: handle, agentName: "maintenance-daemon", now: fixedReferenceTime).first)
        #expect(stored.id == "maintenance-1773500966535-0")
        #expect(stored.agentName == "maintenance-daemon")
        #expect(stored.entry == "cycle complete")
        #expect(stored.topic == "maintenance")
        #expect(stored.wing == "custom-wing")
        #expect(stored.room == "custom-room")
        #expect(stored.filedAt == Date(timeIntervalSince1970: 1_773_500_966))
        #expect(stored.embeddingModelID == (quiesced ? "no-embedding" : "model-v1"))
        #expect(stored.tombstonedAt == nil)
        #expect(stored.removedByBatch == "batch-1")
        #expect(stored.operationalBitmap == 16)
        #expect(stored.reward == 0.75)
        #expect(stored.rewardProvenance == "user-rating")
        await #expect(throws: (any Error).self) { try await kit.addDiaryEntry(in: handle, entry, now: fixedReferenceTime) }
        try await kit.close(handle)
        let error = await #expect(throws: GeniusLocusKitError.self) { try await kit.addDiaryEntry(in: handle, entry, now: fixedReferenceTime) }
        if case .estateNotOpen = error {} else { Issue.record("expected estateNotOpen, got \(String(describing: error))") }
    }

    /// A `readDiaryEntries` that builds the handle's diary store seeds the
    /// estate's shared HLC with the caller's instant (GENIUSLOCUSKIT_SPEC I-8),
    /// so a later write stamped at an earlier instant still carries that
    /// physical time: 2030-03-17T17:46:40.250Z, past any wall clock this runs on.
    @Test("readDiaryEntries seeds the estate clock with the caller's instant")
    func readDiaryEntriesSeedsTheEstateClockWithTheCallersInstant() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "diary-clock")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        let drawer = try await kit.capture(handle, CaptureFrame(content: "diary clock target", channel: .typed,
            room: "notes", latticeAnchor: .udc("100"), addedBy: "diary-clock",
            embeddingModelID: "test-model-v1"), now: fixedReferenceTime)

        _ = try await kit.readDiaryEntries(in: handle, agentName: "maintenance-daemon",
                                           now: Date(timeIntervalSince1970: 1_900_000_000.25))
        try await kit.withdraw(handle, WithdrawFrame(rowID: drawer.id, reason: "clock"), now: fixedReferenceTime)

        let trail = try await kit.estate(for: handle).auditTrail(rowID: drawer.id)
        #expect(trail.last?.hlc.physicalTime == 1_900_000_000_250)
    }
}
