// Corpus+DrainClock.swift
//
// The corpus's drain-clock setter (`setDrainClock`), the clock the ingest
// drain reads `onEncoded`'s encode-end instant from (S-521).
//
// No test file of its own: the setter's only observable effect is the instant
// a drain hands to `onEncoded`, which takes a constructed corpus, its stores
// and a queue drain. Covered by
// `corpusOnEncodedCarriesTheInjectedDrainClockInstant` in
// Tests/Integration/CorpusKitIntegrationTests/CorpusOnEncodedDrainClockTests.swift.

import Foundation

extension Corpus {
    /// Install the clock the drain reads `onEncoded`'s encode-end instant from.
    public func setDrainClock(_ clock: @escaping @Sendable () -> Date) {
        drainClock = clock
    }
}
