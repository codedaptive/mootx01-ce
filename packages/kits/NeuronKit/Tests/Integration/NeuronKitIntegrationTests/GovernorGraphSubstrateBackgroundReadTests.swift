import os
import Testing
@testable import GeniusLocusKit
@testable import NeuronKit

@Suite struct GovernorGraphSubstrateBackgroundReadTests {
    @Test func recallKGFactsUsesBackgroundRead() async throws {
        let estate = try await DreamStateEstate.open()
        let substrate = GovernorGraphSubstrate.estate(kit: estate.kit, handle: estate.handle)
        let observed = OSAllocatedUnfairLock<[Bool]>(initialState: [])

        try await ForegroundGate.$kgFactReadProbe.withValue({ busy in
            observed.withLock { $0.append(busy) }
        }) {
            _ = try await substrate.recallKGFacts()
        }

        try await estate.close()
        #expect(observed.withLock { $0 } == [false])
    }
}
