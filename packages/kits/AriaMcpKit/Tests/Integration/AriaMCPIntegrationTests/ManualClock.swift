// ManualClock.swift: the auth server time source FirstPartyServerFixtures.makeServer injects.

import Foundation

/// The fixed clock `makeServer` injects as the auth server's time source, so
/// session issue and expiry instants are reproducible. No test in this target moves it.
final class ManualClock: @unchecked Sendable {
    private let lock = NSLock()
    private var value: UInt64 = 1_766_000_100

    var seconds: UInt64 {
        lock.lock(); defer { lock.unlock() }
        return value
    }
}
