import Foundation
import Testing
import GeniusLocusKit
@testable import NeuronKit

@Suite struct DreamingBetaLastSeenTests {
    @Test func legacyStateDecodesWithEmptyLastSeen() throws {
        let json = #"{"proposedKeys":["a|b"],"lastReindexVocab":4,"consolidated":{"a|b":0.3},"cycleCount":2,"coRecallCounts":{"a|b":1}}"#
        let state = try JSONDecoder().decode(DreamingDaemonState.self, from: Data(json.utf8))
        #expect(state.lastCoRecalledAt == [:])
        #expect(state.consolidated == ["a|b": 0.3])
        #expect(state.coRecallCounts == ["a|b": 1])
        #expect(state.cycleCount == 2)
    }

    @Test func legacyPolicyDecodesWithDefaultWindow() throws {
        let json = #"{"minSuccessRate":0.4,"minConfidence":0.8,"minAttempts":5,"tickIntervalMs":1000,"eventObservationThreshold":2}"#
        let policy = try JSONDecoder().decode(DreamingPolicy.self, from: Data(json.utf8))
        #expect(policy.betaPruneWindowSeconds == 1_209_600)
        #expect(policy.minSuccessRate == 0.4)
        #expect(policy.minConfidence == 0.8)
        #expect(policy.minAttempts == 5)
        #expect(policy.tickIntervalMs == 1000)
        #expect(policy.eventObservationThreshold == 2)
    }

    @Test func defaultWindowIsFourteenDays() {
        #expect(DreamingPolicy.defaultBetaPruneWindowSeconds == 1_209_600)
        #expect(DreamingPolicy.default.betaPruneWindowSeconds == 1_209_600)
    }

}
