import Foundation
import GeniusLocusKitTestSupport
import Testing
@testable import GeniusLocusKit

@Suite("Root rebuild before rollups land")
struct RootRebuildBeforeLandedTests {
    @Test func rootRebuildBeforeLanded() async throws {
        let (kit, handle) = try await openBareEstate()
        #expect(await kit.roomRollupsLanded[handle] == nil)
        kit.foregroundGate.enter()
        let result = try await kit.runDutyBatch(.rootRebuild, in: handle, now: Date(timeIntervalSince1970: 1_800_000_000))
        kit.foregroundGate.leave()
        #expect(result.units == 0)
        #expect(result.subject == nil)
        #expect(result.gaveWay == false)
        try await kit.close(handle)
    }
}
