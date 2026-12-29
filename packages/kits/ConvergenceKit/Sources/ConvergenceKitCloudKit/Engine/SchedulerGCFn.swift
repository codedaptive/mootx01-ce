// SchedulerGCFn.swift
//
// The optional GC closure type AdaptivePollScheduler calls after each successful pull.

/// GC closure: called with the current wall-clock ms after each successful pull.
/// The closure checks whether the GC interval has elapsed and runs
/// `TombstoneGC.compact` if so. Errors are swallowed by the caller —
/// a GC failure is non-fatal to the convergence loop.
///
/// Production: wraps `CloudKitStateActor.gcIfDue(nowMs:)`.
/// Tests: pass a fake that records calls or asserts timing.
/// Nil (default): GC is disabled for this scheduler instance.
public typealias SchedulerGCFn = @Sendable (Int64) async throws -> Void
