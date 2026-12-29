import Foundation
import GeniusLocusKitTestSupport
import Testing
@testable import GeniusLocusKit

@Suite("Duty census in the close window")
struct DutyCensusCloseWindowTests {
    @Test("duty debt refuses a stale handle and writes no census", arguments: Staleness.allCases)
    func dutyDebtRefusesStaleHandleWithNoCensus(_ staleness: Staleness) async throws {
        let (opener, handle) = try await openBareEstate()
        let now = Date(timeIntervalSince1970: 1_767_225_600)
        @Sendable func expectRefusal(_ kit: GeniusLocusKit) async throws {
            try #require(await kit.subjectProducers[handle] == nil)
            await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
                _ = try await kit.dutyDebt(.subjectBackfill, in: handle, now: now)
            }
            #expect(await kit.dutyCensusByHandle[handle] == nil)
        }
        if staleness == .closed {
            try await opener.withCloseWindow(handle) { try await expectRefusal(opener) }
        } else {
            try await expectRefusal(GeniusLocusKit())
        }
        try await opener.close(handle)
    }

    @Test("a retrain outcome after close drops its entry without recording an outcome",
          arguments: [false, true])
    func recordRetrainOutcome(completed: Bool) async throws {
        let (kit, handle) = try await openBareEstate()
        await kit.basisRetrainBegan(handle)
        try #require(await kit.retrainEntryCensusCursors.keys.contains(handle))
        try await kit.withCloseWindow(handle) {
            await kit.recordRetrainOutcome(handle, completed: completed)
            #expect(await !kit.retrainEntryCensusCursors.keys.contains(handle))
            #expect(await kit.lastReindexCompleted[handle] == nil)
            #expect(await kit.dutyCensusByHandle[handle] == nil)
        }
        try await kit.close(handle)
    }
}
