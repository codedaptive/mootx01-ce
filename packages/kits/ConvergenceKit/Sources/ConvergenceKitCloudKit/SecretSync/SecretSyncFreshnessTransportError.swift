// SecretSyncFreshnessTransportError.swift
//
// SecretSyncFreshnessTransport failures.

/// Fixed, payload-free freshness failures.
public enum SecretSyncFreshnessTransportError: Error, Sendable, Equatable {
    case rollbackOrRestoreMismatch
    case forkDetected
    case catchUpIncomplete
    case cloudHeadUnavailable
    case invalidCloudHead
    case transportFailure
}
