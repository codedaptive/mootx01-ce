// SchedulerPullFn.swift
//
// The pull closure type AdaptivePollScheduler invokes once per poll cycle.

import ConvergenceKit

/// Pull closure: invoked by the scheduler to pull inbound changes.
/// Returns a SyncReceipt whose `pulled` count drives tier accounting.
public typealias SchedulerPullFn = @Sendable () async throws -> SyncReceipt
