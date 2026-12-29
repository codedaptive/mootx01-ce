// BenchClockWallClockTests.swift: BenchClock in wall-clock mode (no env key, empty or unparseable value).
import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

@Suite("BenchClock — wall-clock mode")
struct BenchClockWallClockTests {

    /// With no env key, isPinned is false and now() returns a fresh Date each time.
    @Test func wallClockModeNotPinned() {
        let clock = BenchClock(environment: [:])
        #expect(!clock.isPinned, "clock must NOT be pinned when env key is absent")
        #expect(clock.pinnedBase == nil, "pinnedBase must be nil in wall-clock mode")
    }

    /// now() in wall-clock mode returns Date() — verify it is close to real time
    /// (within 1 second, which proves it is not some fixed value).
    @Test func wallClockModeReturnsRealTime() {
        let clock = BenchClock(environment: [:])
        let before = Date()
        let t = clock.now()
        let after = Date()
        #expect(t >= before && t <= after,
            "wall-clock now() must fall within [before, after]; got \(t)")
    }

    /// Empty string value behaves the same as absent key — wall-clock mode.
    @Test func emptyEnvValueIsWallClockMode() {
        let clock = BenchClock(environment: [BenchClock.envKey: ""])
        #expect(!clock.isPinned,
            "empty env value must not activate pinned mode; isPinned should be false")
    }

    /// Unparseable value falls back to wall-clock mode (no crash).
    @Test func unparseableEnvValueIsWallClockMode() {
        let clock = BenchClock(environment: [BenchClock.envKey: "not-a-date"])
        #expect(!clock.isPinned,
            "unparseable env value must not activate pinned mode; isPinned should be false")
    }
}
