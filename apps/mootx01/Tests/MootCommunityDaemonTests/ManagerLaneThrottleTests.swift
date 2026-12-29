import Foundation
import Testing
@testable import MootCommunityDaemon

@Suite struct ManagerLaneThrottleTests {
    @Test func firstFourFailuresDoNotLock() {
        var throttle = ManagerLaneThrottle()
        let now = Date(timeIntervalSince1970: 1_000)
        for _ in 0..<4 {
            throttle.recordFailure(now: now)
            #expect(throttle.retryAfter(now: now) == nil)
        }
    }

    @Test func lockoutsDoubleAndCap() {
        var throttle = ManagerLaneThrottle()
        var now = Date(timeIntervalSince1970: 1_000)
        for _ in 0..<4 { throttle.recordFailure(now: now) }
        for seconds: TimeInterval in [30, 60, 120, 240, 480, 900, 900] {
            throttle.recordFailure(now: now)
            #expect(throttle.retryAfter(now: now) == seconds)
            now = now.addingTimeInterval(seconds)
            #expect(throttle.retryAfter(now: now) == nil)
        }
    }

    @Test func retryAfterCountsDownAndExpires() {
        var throttle = ManagerLaneThrottle()
        let now = Date(timeIntervalSince1970: 1_000)
        for _ in 0..<5 { throttle.recordFailure(now: now) }
        #expect(throttle.retryAfter(now: now.addingTimeInterval(12.5)) == 17.5)
        #expect(throttle.retryAfter(now: now.addingTimeInterval(30)) == nil)
        #expect(throttle.retryAfter(now: now.addingTimeInterval(31)) == nil)
    }

    @Test func successResetsFailureCountAndLockout() {
        var throttle = ManagerLaneThrottle()
        let now = Date(timeIntervalSince1970: 1_000)
        for _ in 0..<6 { throttle.recordFailure(now: now) }
        throttle.recordSuccess()
        #expect(throttle.retryAfter(now: now) == nil)
        for _ in 0..<4 {
            throttle.recordFailure(now: now)
            #expect(throttle.retryAfter(now: now) == nil)
        }
        throttle.recordFailure(now: now)
        #expect(throttle.retryAfter(now: now) == 30)
    }
}
