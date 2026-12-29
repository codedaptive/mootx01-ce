// AdaptivePollSchedulerBackoffTests: the K-437 tests of a server retry-after: clamped to the idle cap, or a NaN ignored.

import Testing
import Foundation
import CloudKit
import ConvergenceKit
@testable import ConvergenceKitCloudKit

extension AdaptivePollSchedulerBackoffTests {

    /// Harness: pull 1 is non-empty (fast tier, 20 000 ms); pull 2 throws
    /// `.requestRateLimited` with `retryAfter` as `CKErrorRetryAfterKey`; later
    /// pulls are empty. Returns the first three sleep durations the scheduler
    /// requests; the third follows the rate-limited pull.
    ///
    /// The policy has jitterFraction 0, so its attempt-0 delay equals `baseDelay`.
    /// By default that is 1 s; the NaN test uses 30 s to exceed the fast tier.
    private static func sleepDurationsAfterRateLimit(
        retryAfter: Double,
        baseDelay: Double = 1.0
    ) async -> [Duration] {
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
                    // Rate-limit carrying the server-supplied retry-after value.
                    throw CKError(.requestRateLimited,
                                  userInfo: [CKErrorRetryAfterKey: NSNumber(value: retryAfter)])
                default:
                    return .empty
                }
            },
            sleep: { try await sleeper.sleep($0) },
            retryPolicy: RetryPolicy(baseDelay: baseDelay, maxDelay: 60.0, jitterFraction: 0.0),
            jitterSource: { 0.5 }
        )
        return await requestedSleeps(3, from: scheduler, sleeper: sleeper)
    }

    /// A huge finite server retry-after must not trap the scheduler.
    /// RetryPolicy.delay returns max(jittered, suggested) with no upper bound, so the
    /// backoff floor here is 1e300 s. Converting that to ms with Int64(_ * 1_000)
    /// traps. The floor is clamped to PollTierPolicy.idleIntervalMs (300 000 ms), so
    /// the sleep after the error is max(fast 20 000, 300 000) = 300 000 ms.
    @Test("K-437: a retry-after of 1e300 s is clamped to the 300 000 ms idle cap")
    func retryAfterHugeFiniteClampsToIdleCap() async throws {
        let durations = await Self.sleepDurationsAfterRateLimit(retryAfter: 1e300)
        #expect(durations.count >= 3,
                "expected ≥3 recorded sleep durations; got \(durations.count)")
        if durations.count >= 3 {
            #expect(durations[2] == .milliseconds(300_000),
                    "retry-after 1e300 s must clamp the sleep to 300 000 ms; got \(durations[2])")
        }
    }

    /// A +infinity server retry-after must not trap the scheduler.
    /// max(jittered, +inf) is +inf, and +inf * 1_000 converted with Int64(_:) traps.
    /// The floor is clamped to PollTierPolicy.idleIntervalMs (300 000 ms), so the
    /// sleep after the error is 300 000 ms.
    @Test("K-437: a retry-after of +infinity is clamped to the 300 000 ms idle cap")
    func retryAfterInfinityClampsToIdleCap() async throws {
        let durations = await Self.sleepDurationsAfterRateLimit(retryAfter: .infinity)
        #expect(durations.count >= 3,
                "expected ≥3 recorded sleep durations; got \(durations.count)")
        if durations.count >= 3 {
            #expect(durations[2] == .milliseconds(300_000),
                    "retry-after +infinity must clamp the sleep to 300 000 ms; got \(durations[2])")
        }
    }

    /// A finite retry-after above the idle cap is clamped to it.
    /// 600 s is 600 000 ms, which converts without trapping, so the bug here is the
    /// missing cap: the floor would be twice the idle interval. The cap applies to
    /// every suggestion whose ms value is at least 300 000.
    @Test("K-437: a retry-after of 600 s is clamped to the 300 000 ms idle cap")
    func retryAfterAboveIdleCapClampsToIdleCap() async throws {
        let durations = await Self.sleepDurationsAfterRateLimit(retryAfter: 600)
        #expect(durations.count >= 3,
                "expected ≥3 recorded sleep durations; got \(durations.count)")
        if durations.count >= 3 {
            #expect(durations[2] == .milliseconds(300_000),
                    "retry-after 600 s must clamp the sleep to 300 000 ms; got \(durations[2])")
        }
    }

    /// A NaN server retry-after is ignored and the policy's own
    /// 30 s delay is used. This exceeds the fast tier's 20 s interval, so a floor
    /// incorrectly reset to zero would produce 20 s rather than the expected 30 s.
    /// NaN must neither trap nor become the cap.
    @Test("K-437: a NaN retry-after is ignored and the policy delay is used")
    func retryAfterNaNIsIgnored() async throws {
        let durations = await Self.sleepDurationsAfterRateLimit(retryAfter: .nan, baseDelay: 30.0)
        #expect(durations.count >= 3,
                "expected ≥3 recorded sleep durations; got \(durations.count)")
        if durations.count >= 3 {
            #expect(durations[2] == .milliseconds(30_000),
                    "a NaN retry-after must use the policy delay; expected 30 000 ms; got \(durations[2])")
        }
    }
}
