// FirstPartyAuthServerTests+Support.swift: test doubles shared by the first-party auth suites (clock, root gate, gated root provider, random counter).
import Testing
import Foundation
import CryptoKit
@testable import AriaMCP
import AriaMCPTestSupport

// MARK: - Test doubles

/// A clock the tests drive by hand. Injected everywhere a security deadline is
/// evaluated, because expiry that cannot be advanced cannot be tested.
final class ManualClock: @unchecked Sendable {
    private let lock = NSLock()
    private var value: UInt64 = 1_766_000_100

    var seconds: UInt64 {
        lock.lock(); defer { lock.unlock() }
        return value
    }

    func advance(_ delta: UInt64) {
        lock.lock(); defer { lock.unlock() }
        value += delta
    }
}

/// A releasable suspension point.
///
/// Real providers suspend for a Keychain read; `FixedFirstPartyRootProvider`
/// returns immediately and may not suspend at all, which would make a
/// reentrancy test depend on luck. This gate parks every caller until it is
/// opened, so the window under test is deterministic.
actor RootGate {
    private var waiters: [CheckedContinuation<Void, Never>] = []
    private var isOpen = false

    func wait() async {
        // Once opened the gate stops suspending. That is why a test MUST park
        // every caller it cares about BEFORE opening: releasing early lets the
        // remaining callers run straight through, one at a time, which is
        // exactly the serialized order a broken implementation survives.
        if isOpen { return }
        await withCheckedContinuation { waiters.append($0) }
    }

    func open() {
        isOpen = true
        let parked = waiters
        waiters.removeAll()
        for waiter in parked { waiter.resume() }
    }

    /// How many callers are suspended right now.
    var waitingCount: Int { waiters.count }

    /// Park until at least `count` callers are suspended.
    ///
    /// Bounded and FAIL-CLOSED: it gives up after `maxYields` scheduler turns
    /// and returns `false` rather than hanging the suite. A test that cannot
    /// assemble the concurrency it needs must fail loudly, not quietly weaken
    /// into a serial test that passes for the wrong reason.
    ///
    /// - Returns: `true` when `count` callers are parked; `false` on timeout.
    func waitUntilWaiting(atLeast count: Int, maxYields: Int = 2_000_000) async -> Bool {
        var spins = 0
        while waiters.count < count {
            if spins >= maxYields { return false }
            spins += 1
            await Task.yield()
        }
        return true
    }
}

/// A root provider that parks on a shared gate before returning the root.
struct GatedRootProvider: FirstPartyRootProviding {
    let root: [UInt8]
    let gate: RootGate
    var credentialGeneration: UInt64 { 1 }

    func installationRoot() async throws -> [UInt8] {
        await gate.wait()
        return root
    }
}

/// Deterministic stand-in for `SecRandomCopyBytes`. Counter-driven so nonces and
/// session identifiers are distinct and reproducible across a run.
final class RandomCounter: @unchecked Sendable {
    private let lock = NSLock()
    private var counter: UInt64 = 0

    func next(_ count: Int) -> [UInt8] {
        lock.lock(); defer { lock.unlock() }
        counter += 1
        var out = [UInt8](repeating: 0, count: count)
        for index in 0..<min(8, count) {
            out[index] = UInt8(truncatingIfNeeded: counter >> (UInt64(index) * 8))
        }
        return out
    }
}
