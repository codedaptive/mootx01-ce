import Foundation
import Testing
import AriaResidentTestSupport
import GeniusLocusKit
@testable import AriaResident

@Suite("Signal duties on a closed estate")
struct EnqueueSignalDutyTests {
    @Test(arguments: [DutyKind.anomalySweep, .spanEncode, .factExtraction])
    func enqueueSignalDutyAnswersZeroForAClosedEstate(kind: DutyKind) async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        try await kit.close(handle)

        let result = try await AriaResident.enqueueSignalDuty(
            kind, kit: kit, handle: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        #expect(result == 0)
    }
}
