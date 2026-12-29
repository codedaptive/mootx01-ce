// BenchClockTests.swift: the BenchClock pinned-mode suite, and the overview of all four BenchClock
// suites (the others are BenchClockWallClockTests.swift, BenchClockDispatcherIntegrationTests.swift
// and BenchClockSchemaSurfaceTests.swift).
import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

// BenchClockTests — unit tests for the deterministic replay clock seam.
//
// Three surfaces under test:
//   A. BenchClock unit — provider returns pinned sequence under env, wall
//      clock without env. This is the primary gate: the seam must be
//      transparent when unpinned and deterministic when pinned.
//   B. ToolDispatcher integration — benchClock.isPinned reflects the env dict
//      the dispatcher was constructed with; the outer dispatch() calls
//      benchClock.now() so the seam is wired end-to-end (not just on BenchClock).
//   C. Schema surface — tool schemas carry no mention of MOOT_BENCH_EPOCH_NOW.
//      The env var is an internal measurement seam; leaking it into tool schemas
//      would break the contract and expose implementation details to MCP clients.

// MARK: - A. BenchClock unit tests

@Suite("BenchClock — pinned mode")
struct BenchClockPinnedTests {

    static let pinnedEnv = [BenchClock.envKey: "2026-07-25T00:00:00Z"]

    /// In pinned mode, now() returns base + 0s, base + 1s, base + 2s…
    @Test func pinnedModeReturnsBaseSequence() throws {
        let clock = BenchClock(environment: Self.pinnedEnv)
        #expect(clock.isPinned, "clock must be pinned when env key is set")

        let t0 = clock.now()
        let t1 = clock.now()
        let t2 = clock.now()

        // Each successive call advances by exactly 1 second.
        #expect(t1.timeIntervalSince(t0) == 1.0,
            "second call must be exactly 1s after first; got \(t1.timeIntervalSince(t0))")
        #expect(t2.timeIntervalSince(t1) == 1.0,
            "third call must be exactly 1s after second; got \(t2.timeIntervalSince(t1))")
    }

    /// Two independent BenchClock instances built from the same env produce the
    /// SAME sequence — same base, same counter starting at 0. This models two
    /// separate server launches from the same seed.
    @Test func twoInstancesFromSameSeedProduceSameSequence() {
        let c1 = BenchClock(environment: Self.pinnedEnv)
        let c2 = BenchClock(environment: Self.pinnedEnv)

        let t1a = c1.now()
        let t2a = c2.now()
        #expect(t1a == t2a, "first call from same env must produce identical Date")

        let t1b = c1.now()
        let t2b = c2.now()
        #expect(t1b == t2b, "second call from same env must produce identical Date")
    }

    /// Base instant matches the parsed ISO8601 value.
    @Test func baseInstantMatchesEnvValue() throws {
        let clock = BenchClock(environment: Self.pinnedEnv)
        let base = try #require(clock.pinnedBase, "pinnedBase must be non-nil in pinned mode")

        let fmt = ISO8601DateFormatter()
        let expected = try #require(fmt.date(from: "2026-07-25T00:00:00Z"),
            "test env value must be a valid ISO8601 instant")

        #expect(base == expected,
            "pinned base must equal the parsed env instant; got \(base)")
    }

    /// Fractional-seconds variant is accepted.
    @Test func fractionalSecondsVariantIsParsed() {
        let env = [BenchClock.envKey: "2026-07-25T12:30:45.500Z"]
        let clock = BenchClock(environment: env)
        #expect(clock.isPinned,
            "clock must be pinned when env key carries fractional-seconds instant")
    }
}
