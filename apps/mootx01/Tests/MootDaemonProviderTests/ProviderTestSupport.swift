import Foundation
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Test support: counting adversarial fakes
//
// Every fake in ProviderLifecycleFakes.swift, and CountingKeychain and
// CountingEstate in ProviderFakes.swift, record every invocation through
// CallRecorder; FakeReadback and FakeResolver in ProviderFakes.swift return
// fixed values and do not count. The central negative claims — "the race
// loser invokes zero Keychain/estate/bind/publish callbacks", "no handover
// callback occurs out of order", "rotation revokes before republish" — are
// only provable by fakes that record every invocation in one shared, ordered
// event log. Silence in the log is the evidence.

/// A lock-guarded ordered event log shared across fakes.
final class CallRecorder: @unchecked Sendable {
    private let lock = NSLock()
    private var log: [String] = []

    func record(_ event: String) {
        lock.lock()
        defer { lock.unlock() }
        log.append(event)
    }

    var events: [String] {
        lock.lock()
        defer { lock.unlock() }
        return log
    }

    func count(prefix: String) -> Int {
        events.filter { $0.hasPrefix(prefix) }.count
    }

    /// Index of the first event with `prefix`, or nil.
    func firstIndex(prefix: String) -> Int? {
        events.firstIndex { $0.hasPrefix(prefix) }
    }
}

// MARK: Identities

/// The test team. Any resemblance to a real team identifier is deliberate
/// absence of resemblance.
let testTeam = "TESTTEAM99"

/// A fully eligible signed identity.
func eligibleIdentity(
    signingClass: SignedProcessIdentity.SigningClass = .developerID,
    team: String = testTeam,
    bundle: String = "com.codedaptive.mootx01.test-shell"
) -> SignedProcessIdentity {
    SignedProcessIdentity(
        signingClass: signingClass,
        teamIdentifier: team,
        applicationGroups: [ProviderEligibilityJudge.requiredAppGroup],
        keychainAccessGroups: [team + "." + ProviderEligibilityJudge.requiredKeychainGroupSuffix],
        bundleIdentifier: bundle
    )
}

/// Judge an eligible identity into a `ProviderEligibility` for components
/// that require the proof value.
func makeEligibility() throws -> ProviderEligibility {
    try ProviderEligibilityJudge.judge(eligibleIdentity())
}

// MARK: Deterministic clock and randomness

/// A settable deterministic clock.
final class FixedClock: @unchecked Sendable {
    private let lock = NSLock()
    private var value: UInt64

    init(_ value: UInt64 = 1_700_000_000) { self.value = value }

    var now: UInt64 {
        lock.lock()
        defer { lock.unlock() }
        return value
    }

    func advance(by seconds: UInt64) {
        lock.lock()
        defer { lock.unlock() }
        value += seconds
    }

    var closure: ProviderClock { { self.now } }
}

/// Deterministic "randomness": a counter-stamped repeating pattern, so tests
/// can predict minted bytes exactly.
final class SeededRandom: @unchecked Sendable {
    private let lock = NSLock()
    private var counter: UInt8

    init(seed: UInt8 = 7) { self.counter = seed }

    func bytes(_ count: Int) -> [UInt8] {
        lock.lock()
        defer { lock.unlock() }
        counter &+= 1
        return [UInt8](repeating: counter, count: count)
    }

    var closure: ProviderRandomness { { self.bytes($0) } }
}
