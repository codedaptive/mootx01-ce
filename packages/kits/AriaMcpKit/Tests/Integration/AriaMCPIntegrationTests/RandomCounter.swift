// RandomCounter.swift: the randomness source FirstPartyServerFixtures.makeServer injects.

import Foundation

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
