import Foundation
import Testing
import GeniusLocusKit
@testable import AriaResident

@Suite("Startup fact extraction spec")
struct StartupFactExtractionSpecTests {
    typealias Cycle = @Sendable (Date) async throws -> Int

    @Test("a cycle gives the fact-extraction spec at the configured cadence; no cycle gives none", arguments: [
        (Cycle?.none, 120.0, false),
        ({ _ in 0 } as Cycle?, 120.0, true),
    ])
    func startupSpec(cycle: Cycle?, cadenceSeconds: TimeInterval, expectSpec: Bool) throws {
        let spec = AriaResident.startupFactExtractionSpec(cycle: cycle, cadenceSeconds: cadenceSeconds)
        guard expectSpec else {
            #expect(spec == nil)
            return
        }
        let built = try #require(spec)
        #expect(built.name == "fact-extraction")
        guard case .interval(let seconds) = built.trigger else {
            Issue.record("trigger is not an interval")
            return
        }
        #expect(seconds == 120)
        #expect(built.freshnessTarget == 240)
    }
}
