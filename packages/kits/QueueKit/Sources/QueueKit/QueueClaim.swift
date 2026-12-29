// QueueClaim.swift
//
// Claim-size constants for callers that drain a queue in repeated passes.

import Foundation

/// Claim-size constants for callers that drain a queue in repeated passes.
public enum QueueClaim {
    /// Jobs one claim pass takes when a caller drains the whole backlog by
    /// repeating passes until one comes back empty (a backend's own watch loop,
    /// a pump). The backlog is still fully handled, but progress lands every
    /// pass and a stopped process holds at most one pass of claimed jobs.
    public static let defaultBatchLimit = 2048

    static let gateRetryInterval: Duration = .milliseconds(200)
}
