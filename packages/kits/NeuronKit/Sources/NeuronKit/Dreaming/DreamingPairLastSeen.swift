// DreamingPairLastSeen.swift
//
// The last-co-recalled time of each dreaming pair and REM-BETA's age prune
// over it (S-623). Without an age rule a pair that was co-recalled once and
// never clears the decision gate stays in `consolidated` and `coRecallCounts`
// forever, so both maps grow with every pair the estate has ever co-recalled.
// BETA drops an unconfident pair that has not been co-recalled for
// `DreamingPolicy.betaPruneWindowSeconds`; a confident pair is kept, since it
// is the evidence a dreamed association rests on.
//
// Pure functions of their arguments; the daemon holds the state and calls
// these. The Rust port's `pair_last_seen.rs` implements the same rules.

import Foundation

enum DreamingPairLastSeen {

    /// `lastSeen` with every key of `consolidated` ∪ `coRecallCounts` that
    /// has no time stamped `now`. Keys that already have a time keep it, and
    /// keys of `lastSeen` outside both maps are kept too.
    ///
    /// A pair restored from state saved before last-seen times existed has
    /// no time; stamping it with the first cycle's `now` starts its window
    /// there rather than pruning it at once.
    static func stampingUnseen(
        _ lastSeen: [String: Date],
        consolidated: [String: Float],
        coRecallCounts: [String: Int],
        at now: Date
    ) -> [String: Date] {
        var stamped = lastSeen
        for key in Set(consolidated.keys).union(coRecallCounts.keys) where stamped[key] == nil {
            stamped[key] = now
        }
        return stamped
    }

    /// The keys of `consolidated` ∪ `coRecallCounts` that BETA drops for age:
    /// last co-recalled strictly more than `window` seconds before `now`, and
    /// not confident. A pair is confident when its consolidated confidence is
    /// at least `minConfidence` and its co-recall count is at least
    /// `minAttempts`, the same two gates a pair must clear to be emitted; a
    /// key missing from either map is not confident.
    /// A key with no time is never returned.
    static func keysToPrune(
        consolidated: [String: Float],
        coRecallCounts: [String: Int],
        lastSeen: [String: Date],
        now: Date,
        window: TimeInterval,
        minConfidence: Float,
        minAttempts: Int
    ) -> Set<String> {
        Set(consolidated.keys).union(coRecallCounts.keys).filter { key in
            guard let last = lastSeen[key], now.timeIntervalSince(last) > window else { return false }
            guard let confidence = consolidated[key], let count = coRecallCounts[key] else { return true }
            // Negated `>=` so a NaN confidence is not confident, as in the Rust port.
            return !(confidence >= minConfidence) || count < minAttempts
        }
    }
}
