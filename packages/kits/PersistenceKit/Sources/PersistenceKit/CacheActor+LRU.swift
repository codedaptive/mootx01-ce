// CacheActor+LRU.swift
//
// Least-recently-used eviction of hot-tier entries.

import Foundation
import SubstrateTypes

extension CacheActor {
    // MARK: — LRU eviction

    /// Evict the least-recently-used entry (smallest `accessOrder`).
    /// O(n) over the entry count; acceptable for cache sizes bounded by
    /// `ceilingBytes` (typically megabytes with many-kilobyte rows).
    func evictLRU() {
        guard let lruKey = entries.min(by: { $0.value.accessOrder < $1.value.accessOrder })?.key else {
            return
        }
        if let entry = entries.removeValue(forKey: lruKey) {
            totalBytes -= entry.byteSize
        }
    }
}
