// SchedulerSleepFn.swift
//
// The injected sleep type AdaptivePollScheduler waits on between polls.

/// Sleep function: injected so tests control when scheduler sleeps complete.
///
/// Production: the scheduler's default, `{ d in try await Task.sleep(for: d) }`.
/// Tests: the unit and backoff tests pass a sleeper that records each requested
///        interval and suspends until the test releases it or the sleep is
///        cancelled, so the loop advances one interval at a time; the harness
///        test sleeps 5 ms between pulls. `CloudKitStateActor`'s push and drain
///        sleeps use the same type.
public typealias SchedulerSleepFn = @Sendable (Duration) async throws -> Void
