// TemporalCacheKey.swift
//
// The cache key of CachingRowStore's hot tier.

import Foundation
import SubstrateTypes

/// Internal key type that adds the temporal coordinate to a RowHandle.
/// A present read and an as-of snapshot read of the same row produce
/// distinct keys, so they occupy separate cache entries.
struct TemporalCacheKey: Hashable, Sendable {
    let handle: RowHandle
    let asOf: AsOfCoordinate

    init(handle: RowHandle, asOf: AsOfCoordinate) {
        self.handle = handle
        self.asOf = asOf
    }
}
