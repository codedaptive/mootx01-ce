// TrainingDaemonTests+Gate.swift
// TrainingDaemonTests: the threshold gate (suite declared in TrainingDaemonTests.swift).

import Testing
import SubstrateTypes
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension TrainingDaemonTests {
    // MARK: - Gate

    @Test
    func gateDormantBelowThreshold() {
        let gate = TrainingThresholdGate(transitionThreshold: 10)
        let log = makeCaptureLog(count: 4)
        let decision = gate.decide(log: log)
        #expect(!decision.isActive)
        #expect(decision.transitionCount == 4)
        #expect(decision.threshold == 10)
        if case .dormant = decision {} else {
            Issue.record("expected dormant, got \(decision)")
        }
    }

    @Test
    func gateActiveAtThreshold() {
        let gate = TrainingThresholdGate(transitionThreshold: 5)
        let log = makeCaptureLog(count: 5)
        let decision = gate.decide(log: log)
        #expect(decision.isActive)
        #expect(decision.transitionCount == 5)
        #expect(decision.threshold == 5)
    }

    @Test
    func gateActiveAboveThreshold() {
        let gate = TrainingThresholdGate(transitionThreshold: 3)
        let log = makeCaptureLog(count: 12)
        #expect(gate.decide(log: log).isActive)
    }

    @Test
    func gateIgnoresReadOnlyVerbs() {
        let gate = TrainingThresholdGate(transitionThreshold: 5)
        let (log, transitions) = makeMixedLog()
        #expect(
            TrainingThresholdGate.transitionCount(in: log) == transitions,
            "only state-changing verbs feed the transition count")
        #expect(gate.decide(log: log).transitionCount == 5)
        #expect(gate.decide(log: log).isActive,
                "5 state-changing verbs meets threshold 5")
    }

    @Test
    func gateClampsNegativeThresholdToZero() {
        let gate = TrainingThresholdGate(transitionThreshold: -50)
        #expect(gate.transitionThreshold == 0)
        // Zero threshold always admits, even on an empty log.
        #expect(gate.decide(log: UnifiedAuditLog()).isActive)
    }

    @Test
    func provisionalDefaultMatchesDecisionRecord() {
        // the training transition threshold records the
        // provisional default at 500 transitions. The gate type
        // exposes that constant so callers can opt into the recommended
        // floor without hard-coding the number themselves.
        #expect(TrainingThresholdGate.provisionalDefault == 500)
        let gate = TrainingThresholdGate()
        #expect(gate.transitionThreshold == 500)
    }
}
