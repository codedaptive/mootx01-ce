import Foundation
import CorpusKitProviders
import LocusKit
import MootProductIdentity
import OSLog
import QueueKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// Enqueues and drains `kind` until it owes nothing or a pass makes no progress; a retrain
    /// stops after its first pass that ran. A lease held elsewhere is waited out up to four times,
    /// and a fact-extraction retry due within 120 s is waited for. `progress` sees every pass that
    /// ran jobs. The first pass runs at `now`; each later pass runs at `clock()`, or without a clock
    /// at `now` advanced by the time slept.
    ///
    /// Returns the settle's total: `jobsRun`, `unitsPaid`, `refused` and `skippedInadmissible` are
    /// summed over the passes, `madeProgress` is true when any pass made progress, `remainingDebt`
    /// and `leaseHeld` are the last pass's, and `retrainOutcome` is that of the last pass that ran
    /// a retrain, else `noRetrainRan`. A stale handle throws `estateNotOpen`.
    @discardableResult
    func payDutyUntilSettled(
        _ kind: DutyKind, in handle: EstateHandle, now: Date,
        progress: (@Sendable (DutyDrainReport) -> Void)? = nil,
        clock: (@Sendable () -> Date)? = nil
    ) async throws -> DutyDrainReport {
        _ = try estate(for: handle)
        var total = DutyDrainReport(kind: kind, jobsRun: 0, unitsPaid: 0, remainingDebt: 0)
        var now = now
        var slept: TimeInterval?
        var leaseWaits = 0
        while true {
            if let slept { now = clock?() ?? now.addingTimeInterval(slept) }
            if kind == .retrainBasis {
                try await enqueueRetrainBasis(reason: .censusDebt, in: handle, now: now)
            } else {
                try await enqueueDuty(kind, in: handle, now: now)
            }
            let report = try await drainDuty(kind, in: handle, now: now)
            total = total.settleTotal(adding: report)
            if report.jobsRun > 0 { progress?(report) }
            switch try await settleStep(after: report, of: kind, in: handle, now: now,
                                        leaseWaits: &leaseWaits, clock: clock) {
            case .settled: return total
            case .again(let seconds): slept = seconds
            }
        }
    }
}

/// What the settle loop does after a pass.
private enum SettleStep {
    case settled
    /// Run another pass; the seconds the step slept before it.
    case again(slept: TimeInterval)
}

extension GeniusLocusKit {
    /// How many lease TTLs a settle loop waits for another drainer's lease to
    /// clear (a dead holder's lease clears after one).
    private static let maxLeaseWaits = 4
    /// The longest retry wait a settle loop sleeps out. A malformed response
    /// retries at 30 s; longer backoffs mean provider trouble and the
    /// finisher exits instead.
    private static let maxRetryWaitSeconds: TimeInterval = 120

    private func settleStep(
        after report: DutyDrainReport, of kind: DutyKind, in handle: EstateHandle, now: Date,
        leaseWaits: inout Int, clock: (@Sendable () -> Date)?
    ) async throws -> SettleStep {
        if report.leaseHeld && leaseWaits < Self.maxLeaseWaits {
            leaseWaits += 1
            let wait = DrainLease.defaultTTL + 1
            try await Task.sleep(for: .seconds(wait))
            return .again(slept: wait)
        }
        if report.jobsRun == 0 || !report.madeProgress {
            guard kind == .factExtraction,
                  let slept = try await waitForFactRetry(handle, now: now, clock: clock)
            else { return .settled }
            return .again(slept: slept)
        }
        if kind == .retrainBasis || report.remainingDebt == 0 { return .settled }
        return .again(slept: 0)
    }

    /// The seconds slept out to the earliest scheduled retry. Called only when
    /// a batch made no progress, so whatever counts as runnable could not move
    /// this pass; if something is retrying, the pass is a wait, not
    /// settlement. The status is read at the pass's `now`, the instant the
    /// drain ran: a retry counts only while it is due after that instant, so
    /// a later instant would hide one that came due during the batch. The
    /// wait is measured from `clock()` when given, else from `now`. Nil when
    /// nothing is retrying or the wait would exceed `maxRetryWaitSeconds`.
    /// Zero, with no sleep, when the retry is already due.
    private func waitForFactRetry(
        _ handle: EstateHandle, now: Date, clock: (@Sendable () -> Date)?
    ) async throws -> TimeInterval? {
        let status = try await factExtractionWorkStatus(handle, now: now)
        guard status.retrying > 0, let at = status.nextRetryAt else { return nil }
        let wait = at.timeIntervalSince(clock?() ?? now)
        guard wait > 0 else { return 0 }
        guard wait <= Self.maxRetryWaitSeconds else { return nil }
        try await Task.sleep(for: .seconds(wait + 1))
        return wait + 1
    }
}
