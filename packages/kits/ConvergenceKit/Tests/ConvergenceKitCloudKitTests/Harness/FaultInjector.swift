// FaultInjector.swift
//
// Scripted fault-injection actor for convergence harness tests.
// Faults are queued per operation target and dequeued one-at-a-time. The queue
// is deterministic: tests enqueue a known sequence before running the operation
// under test, so there is no randomness. Each dequeued fault triggers exactly
// once; subsequent calls to the same target proceed normally once the queue is empty.
//
// CloudZoneFake consults the injector for the operations in FaultTarget.
// modifyRecords faults apply only to batches containing application data;
// slot-only claims and heartbeats do not consume them.
//
// Usage in tests:
//   let injector = FaultInjector()
//   await cloudZone.setFaults(injector)
//   await injector.enqueue(.networkError(detail: "timeout"), for: .modifyRecords)
//   // The next data-save batch throws; subsequent batches pass.

import Foundation
import CloudKit

/// Sendable actor holding deterministic, per-target FIFO fault queues.
public actor FaultInjector {

    /// Per-target fault queues. Faults are dequeued FIFO.
    private var queues: [FaultTarget: [FaultScript]] = [:]

    /// Create an injector with no queued faults.
    public init() {}

    // MARK: - Public API

    /// Queue a fault for the next eligible call to `target`, after any earlier faults.
    public func enqueue(_ fault: FaultScript, for target: FaultTarget) {
        queues[target, default: []].append(fault)
    }

    /// Dequeue and return the next fault for `target`, or nil if the queue is empty.
    /// Called by CloudZoneFake for the operations supported by FaultTarget.
    func nextFault(for target: FaultTarget) -> FaultScript? {
        guard queues[target]?.isEmpty == false else { return nil }
        return queues[target]?.removeFirst()
    }

    /// True when all queues are empty (all scripted faults have been consumed).
    public var isEmpty: Bool {
        queues.values.allSatisfy { $0.isEmpty }
    }

    // MARK: - Error factory

    /// Build an NSError in CKErrorDomain from a FaultScript. Static so CloudZoneFake
    /// can call it without a FaultInjector reference after dequeuing the fault.
    ///
    /// Partial-batch scripts are interpreted by CloudZoneFake.modifyRecords. For
    /// another target they fall back to a whole-operation networkUnavailable error.
    static func makeError(for fault: FaultScript) -> Error {
        let code: CKError.Code
        switch fault {
        case .networkError:
            code = .networkUnavailable
        case .rateLimitError:
            code = .requestRateLimited
        case .changeTokenExpired:
            code = .changeTokenExpired
        case .serverRecordChanged:
            code = .serverRecordChanged
        case .partialBatchFailure, .partialBatchRateLimit:
            code = .networkUnavailable
        }
        return NSError(domain: CKErrorDomain, code: code.rawValue, userInfo: nil)
    }
}
