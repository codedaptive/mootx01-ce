// Test helpers that step a ManualSleeper, shared by the AdaptivePollScheduler unit and backoff suites.

import Foundation

// MARK: - Test helpers: stepping a ManualSleeper

/// Waits until the loop's next sleep is suspended, then releases it, so one
/// running loop advances one interval. Releasing before the sleep suspends
/// would release nothing and leave that sleep waiting.
func releaseNextSleep(_ sleeper: ManualSleeper) async {
    _ = await waitUntil { !(await sleeper.pendingDurations.isEmpty) }
    await sleeper.releaseAll()
}

/// Lets `window` pass while releasing every sleep the loop requests, every
/// 5 ms as `waitUntil` checks, so a loop that is still running keeps pulling.
/// A stopped or never-started scheduler requests no sleep.
func releaseEverySleep(_ sleeper: ManualSleeper, for window: Duration) async {
    let end = ContinuousClock.now.advanced(by: window)
    while ContinuousClock.now < end {
        await sleeper.releaseAll()
        try? await Task.sleep(for: .milliseconds(5))
    }
}
