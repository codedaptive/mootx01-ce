import Foundation
import GeniusLocusKit
import Testing
@testable import NeuronKit

@Suite("Governor signal tick refusal")
struct GovernorSignalTickRefusalTests {
    // Rust twin: tick_signals_lane_tests.rs.
    @Test(arguments: [
        (name: "ok", refused: false, expectedTicked: true),
        (name: "refused", refused: true, expectedTicked: false),
    ])
    func tickSignalsLaneRefusal(
        _ row: (name: String, refused: Bool, expectedTicked: Bool)
    ) async throws {
        try await withSharedIntellectusLock {
            let governor = FakeGovernorSubstrate().makeGovernor(signalTick: { _ in
                if row.refused { throw GeniusLocusKitError.counterExhausted }
            })
            let report = await governor.tick(now: Date(timeIntervalSince1970: 1_700_000_000))
            #expect(report.signalsTicked == row.expectedTicked)
            await governor.stop()
        }
    }
}
