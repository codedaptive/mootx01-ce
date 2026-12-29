// FaultScript.swift
//
// The scripted failures a FaultInjector queues for CloudZoneFake operations.

/// A scripted failure for a `CloudZoneFake` operation selected by `FaultTarget`.
public enum FaultScript: Sendable, Equatable {

    /// Throw `CKError.networkUnavailable` for the operation.
    /// `detail` labels the script; it is not included in the generated error.
    case networkError(detail: String)

    /// Throw `CKError.requestRateLimited` without a retry-after hint.
    case rateLimitError

    /// Throw `CKError.changeTokenExpired`; the pull path clears its token and re-pulls.
    case changeTokenExpired

    /// Throw `CKError.serverRecordChanged` to simulate a compare-and-swap conflict.
    /// Slot-only saves do not consume `.modifyRecords` faults.
    case serverRecordChanged

    /// Return per-record `networkUnavailable` failures for the first `count` data
    /// records in a `.modifyRecords` batch without throwing the whole call.
    /// Slot records do not consume the failure budget; remaining data records take
    /// the normal merge path. Record-ID deletions are not applied on this path.
    /// Failed entries stay queued for a later push, while successful entries confirm.
    case partialBatchFailure(count: Int)

    /// Like `partialBatchFailure`, but return `requestRateLimited` failures carrying
    /// `retryAfter` seconds under `CKErrorRetryAfterKey`. Use with `.modifyRecords`
    /// to exercise the push path's retry-after floor.
    case partialBatchRateLimit(count: Int, retryAfter: Double)
}
