// TrainingThresholdDecision.swift
//
// The training-daemon admission gate.
//
// Per the training transition threshold the training daemon
// is gated on transition count. Below the threshold the daemon is
// dormant — no enrichment, no matrix updates, no calibration work —
// so a tiny estate pays zero training cost. At or above the threshold
// the daemon is admitted and the pipeline runs under the standing-signal scheduler.
//
// The threshold is manifest-set: the consumer chooses a value at
// estate instantiation and feeds it to the gate. The decision record
// also pins a provisional default (500 transitions) for callers that
// want the recommended floor without authoring their own.
//
// Transition counting. "Transitions" are state-changing audit verbs
// in the unified audit log: `capture`, `mutate`, `withdraw`, `expunge`,
// `reanchor`. Pure-read verbs (`recall`, `propose`, `associate`,
// `learn`, `dreamCompact`, `migrate`) and federation/key-custody verbs
// (`grantIssued`, `grantRevoked`, `keyDecayed`, `physicalKeyDecayed`)
// are intentionally excluded — they do not advance the substrate's row
// state, so they should not move the daemon toward activation. This is
// the same partition the matrix tier uses in `MatrixTier.rebuild` to
// decide which entries feed F / O updates, kept consistent here so a
// calibrated threshold against the audit log matches the cells the
// matrices will see.
//
// Wall-clock age is not part of the gate. Only transition count is
// considered; age and row count are secondary signals that do not trigger
// activation.

import Foundation

// MARK: - Decision

/// Outcome of one `TrainingThresholdGate.decide(...)` call. Carries
/// the gate's verdict and the count it was measured against so the
/// caller (the daemon, diagnostics) can surface a single value rather
/// than re-deriving it.
public enum TrainingThresholdDecision: Sendable, Equatable {
    /// Estate has not yet crossed the configured threshold. The
    /// training daemon must perform no enrichment work; it may surface
    /// a diagnostic emission noting the dormant state.
    case dormant(transitionCount: Int, threshold: Int)

    /// Estate is at or above the configured threshold. The training
    /// daemon admits the enrichment pipeline.
    case active(transitionCount: Int, threshold: Int)

    /// True when the gate admits the pipeline.
    public var isActive: Bool {
        if case .active = self { return true }
        return false
    }

    /// Transition count the decision was measured against. Convenient
    /// for diagnostic emissions that want to report progress toward
    /// the threshold without unpacking the enum.
    public var transitionCount: Int {
        switch self {
        case .dormant(let n, _): return n
        case .active(let n, _): return n
        }
    }

    /// Threshold the decision was measured against.
    public var threshold: Int {
        switch self {
        case .dormant(_, let t): return t
        case .active(_, let t): return t
        }
    }
}
