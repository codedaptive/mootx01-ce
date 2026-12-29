// GeniusLocusKit+RecallTraceTestSeams.swift
//
// Test-only injection of the recall-trace queue seams. Their stored state
// is in GeniusLocusKit.swift beside the recall degradation seams.

import Foundation

extension GeniusLocusKit {

    /// Make the next `enqueueRecallTraceJob` return `.failed` with nothing
    /// queued (single use).
    ///
    /// Intended for tests only (`@testable import`). Never call in production code.
    func _inject(recallTraceEnqueueError error: Error) {
        _testRecallTraceEnqueueError = error
    }

    func _inject(recallTraceInsertError error: Error?, recalledAtMillis: Int64? = nil) {
        _testRecallTraceInsertError = error
        _testRecallTraceInsertRecalledAtMillis = recalledAtMillis
    }

    /// Make the next batch the recall-trace writer commits release its jobs
    /// instead of acking them, as a process that dies between the commit
    /// and the ack leaves them (single use).
    ///
    /// Intended for tests only. Never call in production code.
    func _injectRecallTraceAckLoss() {
        _testRecallTraceAckLoss = true
    }
}
