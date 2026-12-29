// TemporalCausalityFold+LagBucket.swift
//
// Lag bucketing of `TemporalCausalityFold` (TemporalCausalityFold.swift).

import Foundation
import SubstrateTypes

extension TemporalCausalityFold {
    /// Map a minute delta to the smallest lag bucket >= deltaMinutes.
    ///
    /// Out-of-window inputs are rejected upstream by the buffer eviction
    /// inside `fold`. The largest bucket (128) is returned for any
    /// value > 128 — this is the normal path when windowMinutes > 128
    /// and the delta falls between 128 and windowMinutes.
    ///
    /// This is the canonical implementation; GeniusLocusKit's
    /// `MatrixTier.lagBucket(forMinutes:)` delegates to this so a single
    /// authoritative definition exists in SubstrateML.
    public static func lagBucket(forMinutes minutes: Int) -> Int {
        // Walk boundaries in ascending order; return the first that
        // is >= the input. The list is small (8 elements) so linear
        // scan is correct and fast.
        for b in lagBuckets {
            if minutes <= b { return b }
        }
        // Clamp: values above 128 map to 128. Only reachable when
        // callers pass a windowMinutes > 128 and a delta between
        // 128 and windowMinutes. Normal operation: unreachable because
        // the buffer eviction excludes entries > windowMinutes apart.
        return lagBuckets.last ?? 128
    }
}
