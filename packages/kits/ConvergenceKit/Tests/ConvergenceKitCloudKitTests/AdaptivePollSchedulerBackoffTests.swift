// AdaptivePollScheduler CKError backoff tests (CVK-WB6); the K-437 retry-after clamp tests are in AdaptivePollSchedulerBackoffTests+RetryAfterClamp.swift.

import Testing
import Foundation
import CloudKit
import ConvergenceKit
@testable import ConvergenceKitCloudKit

// MARK: - CKError backoff tests

/// Tests that AdaptivePollScheduler honours CKError backoff via RetryPolicy.
///
/// Design notes:
///   - sleep is a ManualSleeper: it records each duration the scheduler
///     requests and suspends until the test releases it. `requestedSleeps`
///     releases the sleeps one at a time, so the loop runs one pull per
///     released interval and the test reads every interval it requested.
///   - retryPolicy and jitterSource are both injected for determinism.
///     `jitterFraction: 0.0` pins jitter to zero regardless of jitterSource.
///   - Effective interval = max(tier interval, backoff floor). Tests observe
///     the sleep duration at index N to verify the correct floor is applied.
///   - Sleep/pull index correspondence (0-based sleeps, 1-based pulls): the
///     loop opens with sleep[0], and sleep[N] is requested right after pull N
///     completes, so sleep[N] reflects the outcome of pulls 1...N.
///   - Each wait in `requestedSleeps` returns as soon as the next sleep
///     arrives. Its 30 s deadline only bounds a failure: under a loaded
///     parallel run the scheduler task can take seconds to first run.
@Suite("AdaptivePollScheduler — CKError backoff (CVK-WB6)")
struct AdaptivePollSchedulerBackoffTests {

    // MARK: - Harness helpers

    /// Starts `scheduler`, releases its sleeps one at a time until it has
    /// requested `count`, then stops it and returns the requested durations.
    /// The last of them is never released, and stop() cancels it, so the loop
    /// has run `count - 1` pulls.
    static func requestedSleeps(
        _ count: Int,
        from scheduler: AdaptivePollScheduler,
        sleeper: ManualSleeper
    ) async -> [Duration] {
        await scheduler.start()
        for _ in 1..<count { await releaseNextSleep(sleeper) }
        _ = await waitUntil { await sleeper.requested.count >= count }
        await scheduler.stop()
        return await sleeper.requested
    }

    // MARK: - Tests

    @Test("throttle with retryAfterSeconds=30 stretches next poll interval to 30 s")
    func throttleWithRetryAfterStretchesNextInterval() async throws {
        // RetryPolicy: baseDelay=1s, jitterFraction=0 → delay(attempt:0)=1s.
        // Since 1s < retryAfterSeconds(30s), the backoff floor becomes 30_000ms.
        // fast-tier interval = 20_000ms < 30_000ms → sleep[2]=30_000ms.
        let sleeper   = ManualSleeper()
        let callCount = Counter()

        let scheduler = AdaptivePollScheduler(
            pull: {
                let n = await callCount.incrementAndGet()
                switch n {
                case 1:
                    // Non-empty pull → tier becomes fast (20 s interval).
                    return SyncReceipt(pushed: 0, pulled: 1, conflicts: 0)
                case 2:
                    // Rate-limit with 30 s server hint → backoffFloor = 30_000 ms.
                    throw CKError(.requestRateLimited,
                                  userInfo: [CKErrorRetryAfterKey: NSNumber(value: 30.0)])
                default:
                    return .empty
                }
            },
            sleep: { try await sleeper.sleep($0) },
            retryPolicy: RetryPolicy(baseDelay: 1.0, maxDelay: 60.0, jitterFraction: 0.0),
            jitterSource: { 0.5 }
        )

        // sleep[2] follows pull 2, the rate-limited one.
        let durations = await Self.requestedSleeps(3, from: scheduler, sleeper: sleeper)
        // sleep[0]=idle(300 000ms), sleep[1]=fast(20 000ms),
        // sleep[2]=max(fast 20 000, backoff floor 30 000)=30 000ms.
        #expect(durations.count >= 3,
                "expected ≥3 recorded sleep durations; got \(durations.count)")
        if durations.count >= 3 {
            #expect(durations[2] == .milliseconds(30_000),
                    "sleep after rate-limit should honour retryAfter=30 s; got \(durations[2])")
        }
    }

    @Test("consecutive retryable failures grow backoff delay to the policy cap")
    func consecutiveFailuresGrowDelayToCap() async throws {
        // RetryPolicy: baseDelay=30s, maxDelay=60s, jitterFraction=0.
        //   attempt 0: delay = 30s > fast(20s) → sleep[2] = 30_000ms
        //   attempt 1: delay = 60s (capped)    → sleep[3] = 60_000ms
        let sleeper   = ManualSleeper()
        let callCount = Counter()

        let scheduler = AdaptivePollScheduler(
            pull: {
                let n = await callCount.incrementAndGet()
                if n == 1 {
                    return SyncReceipt(pushed: 0, pulled: 1, conflicts: 0) // → fast tier
                }
                throw CKError(.networkFailure, userInfo: [:])  // retryableBackoff(nil)
            },
            sleep: { try await sleeper.sleep($0) },
            retryPolicy: RetryPolicy(baseDelay: 30.0, maxDelay: 60.0, jitterFraction: 0.0),
            jitterSource: { 0.5 }
        )

        // sleep[3] follows pull 3, the second consecutive failure.
        let durations = await Self.requestedSleeps(4, from: scheduler, sleeper: sleeper)
        // sleep[3] = max(fast 20_000, backoff floor after attempt 1 = 60_000) = 60_000ms.
        #expect(durations.count >= 4,
                "expected ≥4 recorded sleep durations; got \(durations.count)")
        if durations.count >= 4 {
            #expect(durations[3] == .milliseconds(60_000),
                    "sleep at policy cap should be 60 000 ms; got \(durations[3])")
        }
    }

    @Test("success after retryable failures resets backoff floor to zero")
    func successResetsAttemptCounter() async throws {
        // After one failure backoffFloor=30_000ms; after a success it resets to 0
        // and the next sleep returns to the fast-tier cadence (20_000ms).
        let sleeper   = ManualSleeper()
        let callCount = Counter()

        let scheduler = AdaptivePollScheduler(
            pull: {
                let n = await callCount.incrementAndGet()
                switch n {
                case 1:
                    return SyncReceipt(pushed: 0, pulled: 1, conflicts: 0) // → fast
                case 2:
                    throw CKError(.networkFailure, userInfo: [:]) // → backoffFloor=30_000ms
                case 3:
                    return SyncReceipt(pushed: 0, pulled: 1, conflicts: 0) // reset floor
                default:
                    return .empty
                }
            },
            sleep: { try await sleeper.sleep($0) },
            retryPolicy: RetryPolicy(baseDelay: 30.0, maxDelay: 60.0, jitterFraction: 0.0),
            jitterSource: { 0.5 }
        )

        // sleep[3] follows pull 3, the success that resets the floor.
        let durations = await Self.requestedSleeps(4, from: scheduler, sleeper: sleeper)
        // sleep[2] = max(fast 20_000, backoffFloor 30_000) = 30_000ms (backoff in effect)
        // sleep[3] = max(fast 20_000, backoffFloor 0)      = 20_000ms (reset after success)
        #expect(durations.count >= 4,
                "expected ≥4 recorded sleep durations; got \(durations.count)")
        if durations.count >= 4 {
            #expect(durations[2] == .milliseconds(30_000),
                    "sleep while backoff active should be 30 000 ms; got \(durations[2])")
            #expect(durations[3] == .milliseconds(20_000),
                    "sleep after success should reset to fast-tier 20 000 ms; got \(durations[3])")
        }
    }

    @Test("non-retryable pull error does not stretch the next poll interval")
    func nonRetryableDoesNotStretchInterval() async throws {
        // A permanent CKError (badContainer) is non-retryable; backoff state stays 0.
        // The next sleep must remain at the fast-tier cadence (20_000ms), not stretch.
        let sleeper   = ManualSleeper()
        let callCount = Counter()

        let scheduler = AdaptivePollScheduler(
            pull: {
                let n = await callCount.incrementAndGet()
                if n == 1 {
                    return SyncReceipt(pushed: 0, pulled: 1, conflicts: 0) // → fast
                }
                if n == 2 {
                    throw CKError(.badContainer, userInfo: [:]) // permanent → non-retryable
                }
                return .empty
            },
            sleep: { try await sleeper.sleep($0) },
            retryPolicy: RetryPolicy(baseDelay: 30.0, maxDelay: 60.0, jitterFraction: 0.0),
            jitterSource: { 0.5 }
        )

        // sleep[2] follows pull 2, the non-retryable failure.
        let durations = await Self.requestedSleeps(3, from: scheduler, sleeper: sleeper)
        // sleep[2] = max(fast 20_000, backoffFloor 0) = 20_000ms — backoff NOT applied.
        #expect(durations.count >= 3,
                "expected ≥3 recorded sleep durations; got \(durations.count)")
        if durations.count >= 3 {
            #expect(durations[2] == .milliseconds(20_000),
                    "non-retryable error must not stretch interval; got \(durations[2])")
        }
    }

    @Test("stop() is deterministic even when pull throws retryable errors")
    func teardownDeterministicAfterErrors() async throws {
        let callCount = Counter()
        let sleeper = ManualSleeper()
        let scheduler = AdaptivePollScheduler(
            pull: {
                await callCount.increment()
                throw CKError(.networkUnavailable, userInfo: [:])
            },
            sleep: { try await sleeper.sleep($0) },
            retryPolicy: RetryPolicy(baseDelay: 0.001, maxDelay: 0.01, jitterFraction: 0.0),
            jitterSource: { 0.5 }
        )
        await scheduler.start()

        // Advance three intervals, each ending in a failed pull.
        for _ in 0..<3 { await releaseNextSleep(sleeper) }
        let warmedUp = await waitUntil { await callCount.value >= 3 }
        #expect(warmedUp, "the loop should keep pulling through retryable errors")

        await scheduler.stop()
        let countAfterStop = await callCount.value

        await releaseEverySleep(sleeper, for: .milliseconds(50))

        let countFinal = await callCount.value
        // Allow one extra pull for any pull in-flight at the exact stop moment.
        #expect(countFinal <= countAfterStop + 1,
                "no pulls after stop(); before=\(countAfterStop) after=\(countFinal)")
    }
}
