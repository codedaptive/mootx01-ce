// S-488: Swift's recovery candidate is persisted before it is adopted.
// Swift only: Rust writes under HotState and never swaps array_store.

import Foundation
import Synchronization
import Testing
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit

// The scratch-directory trait and `scratchURL`: SynapseKitIntegrationTestSupport+ScratchTrait.swift;
// `Latch`: SynapseKitIntegrationTestSupport+Synchronisation.swift. The hold:
// RecoveryCandidateAdoptionHoldTests+RecoveryHold.swift; the seed and read helpers:
// RecoveryCandidateAdoptionHoldTests+Fixtures.swift.

@Suite("RecoveryCandidateAdoptionHold", .scratchDirectory)
struct RecoveryCandidateAdoptionHoldTests {
    @Test("recovery persists the candidate before adoption and resumes after release")
    func candidateIsPersistedBeforeAdoption() async throws {
        let sidecarURL = scratchURL("recovery-candidate", "vec")
        let probe = Engram(blocks: 1, 0, 0, 0)
        let payload = VectorPayload(engram: probe)
        let storage = try await makeSeededRecoveryStorage(sidecarURL: sidecarURL, payload: payload)

        let store = VectorStore(storage: storage, sidecarURL: sidecarURL)
        let work = await store._residentNotificationWorkForTesting()
        #expect(work.queued == 0)
        #expect(work.scheduled == false)
        let writesBefore = await store.sidecarWriteCount
        #expect(writesBefore == 0)

        let hold = RecoveryHold()
        defer { hold.release() }
        let returned = Mutex(false)
        await store._setRecoveryCandidateAdoptionHoldForTesting { await hold.arriveOnce() }
        let query = Task {
            defer {
                returned.withLock { $0 = true }
                hold.settled.open()
            }
            return try await store.findNearest(probe: probe, modelID: "recovery-model", limit: 10)
        }

        await hold.settled.wait()
        try #require(hold.reached.withLock { $0 }, "the hold must pause recovery before adoption")
        try #require(returned.withLock { $0 } == false, "the query must not return while recovery is held")
        let persisted = try await loadPersistedLiveItems(sidecarURL: sidecarURL)
        #expect(persisted.liveCount == 2)
        #expect(persisted.liveItemIDs == ["new-a", "new-b"])
        let writesWhileHeld: Int = await store.sidecarWriteCount
        #expect(writesWhileHeld == writesBefore)
        #expect(returned.withLock { $0 } == false)

        await store._setRecoveryCandidateAdoptionHoldForTesting(nil)
        hold.release()
        let hits = try await query.value
        #expect(returned.withLock { $0 })
        let writesAfterRelease: Int = await store.sidecarWriteCount
        #expect(writesAfterRelease == writesBefore + 1)
        let hitItemIDs: Set<String> = Set(hits.map(\.itemID))
        #expect(hitItemIDs == ["new-a", "new-b"])
    }
}
