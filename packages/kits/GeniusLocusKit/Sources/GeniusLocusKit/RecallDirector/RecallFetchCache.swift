// RecallFetchCache.swift — GeniusLocusKit
//
// Part of the FETCH stage of the union-best recall; GeniusLocusKit+recallFetch.swift's
// header gives the stage's read order.

import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import LocusKit
import SynapseKit

/// The per-handle fetch cache: capacity 2, most
/// recent first. An entry serves a later call whose fetch key matches, while
/// the estate's mutation generation is unchanged and within `window` of the
/// entry's `now`.
struct RecallFetchCache: Sendable {
    /// Two entries: the general call and the routed door call of one
    /// question share one; a third key evicts the oldest.
    static let capacity = 2
    /// How long a fetched pool may serve a later call. Thirty seconds spans
    /// a routed second call of one question and no human edit cycle.
    static let window: TimeInterval = 30

    struct Entry: Sendable {
        let key: RecallFetchKey
        var fetched: RecallFetched
        let generation: UInt64
        let at: Date
    }

    private(set) var entries: [Entry] = []

    /// The entry for `key` at `generation`, if it is within the window of
    /// `now` (and not from the future).
    func lookup(_ key: RecallFetchKey, generation: UInt64, now: Date) -> RecallFetched? {
        guard let entry = entries.first(where: { $0.key == key }), entry.generation == generation else { return nil }
        let age = now.timeIntervalSince(entry.at)
        guard age >= 0, age <= Self.window else { return nil }
        return entry.fetched
    }

    /// Store `fetched` under `key`, most recent first, evicting beyond
    /// capacity.
    mutating func store(_ key: RecallFetchKey, _ fetched: RecallFetched, generation: UInt64, now: Date) {
        entries.removeAll { $0.key == key }
        entries.insert(Entry(key: key, fetched: fetched, generation: generation, at: now), at: 0)
        if entries.count > Self.capacity { entries.removeLast(entries.count - Self.capacity) }
    }
}
