// CorpusContentEngine+DrainClock.swift
//
// The engine's drain-clock setter (`setDrainClock`), the clock the encode
// drain reads `onEncoded`'s encode-end instant from (S-521).
//
// No test file of its own: the setter's only observable effect is the instant
// a drain hands to `onEncoded`, which takes a constructed engine, its stores
// and a queue drain. Covered by `onEncodedCarriesTheInjectedDrainClockInstant`
// in Tests/Integration/CorpusKitIntegrationTests/DrainClockOnEncodedTests.swift.

import Foundation

extension CorpusContentEngine {
    /// Install the clock the drain reads `onEncoded`'s encode-end instant from.
    public func setDrainClock(_ clock: @escaping @Sendable () -> Date) {
        drainClock = clock
    }
}
