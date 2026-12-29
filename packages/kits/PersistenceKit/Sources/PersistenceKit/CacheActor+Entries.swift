// CacheActor+Entries.swift
//
// Lookup, admission and eviction of hot-tier entries.

import Foundation
import SubstrateTypes

extension CacheActor {
    // MARK: — Public interface (called from CachingRowStore via await)

    /// Return the cached row for `key`, refreshing its LRU position.
    func get(_ key: TemporalCacheKey) -> StorageRow? {
        guard var entry = entries[key] else { return nil }
        accessCounter += 1
        entry.accessOrder = accessCounter
        entries[key] = entry
        return entry.row
    }

    /// Whether the present-read entry for `handle` is held. Reads `entries`
    /// without touching `accessOrder`, so the test seam observes the hot tier
    /// without changing which entry LRU eviction picks next.
    func isCachedPresent(_ handle: RowHandle) -> Bool {
        entries[TemporalCacheKey(handle: handle, asOf: .present)] != nil
    }

    /// The generation a read that missed the cache admits against.
    func missGeneration() -> UInt64 { generation }

    /// Admit `row` only if no invalidation ran since `expected` was recorded.
    func admit(key: TemporalCacheKey, row: StorageRow, ifGeneration expected: UInt64) {
        guard generation == expected else { return }
        admit(key: key, row: row)
    }

    /// Admit `row` under `key` if it passes the sensitivity gate and the
    /// byte budget allows it. Evicts LRU entries as needed to make room.
    func admit(key: TemporalCacheKey, row: StorageRow) {
        guard config.enabled else { return }
        guard isAdmissible(row) else { return }
        let size = estimatedBytes(row)
        if let existing = entries[key] {
            totalBytes -= existing.byteSize
            entries.removeValue(forKey: key)
        }
        // When ceilingBytes > 0 evict LRU entries until the new row fits.
        // ceilingBytes == 0 means no limit (enabled=false is guarded above).
        if config.ceilingBytes > 0 {
            while !entries.isEmpty, totalBytes + size > config.ceilingBytes {
                evictLRU()
            }
            guard totalBytes + size <= config.ceilingBytes else { return }
        }
        accessCounter += 1
        entries[key] = Entry(row: row, accessOrder: accessCounter, byteSize: size)
        totalBytes += size
    }

    /// Remove the present-read entry for `handle`. Snapshot entries
    /// (.asOf(hlc)) are left intact because pinned snapshot data is
    /// immutable — writes cannot invalidate them.
    func evictPresent(_ handle: RowHandle) {
        generation &+= 1
        let key = TemporalCacheKey(handle: handle, asOf: .present)
        if let entry = entries.removeValue(forKey: key) {
            totalBytes -= entry.byteSize
        }
    }

    /// Remove ALL present-read entries across every table (#53).
    /// Snapshot entries are left intact.
    func evictAllPresent() {
        generation &+= 1
        let toRemove = entries.keys.filter { $0.asOf == .present }
        for key in toRemove {
            if let entry = entries.removeValue(forKey: key) {
                totalBytes -= entry.byteSize
            }
        }
    }

    /// Remove all present-read entries whose table matches. Snapshot
    /// entries are left intact.
    func evictAllPresent(table: String) {
        generation &+= 1
        let toRemove = entries.keys.filter {
            $0.handle.table == table && $0.asOf == .present
        }
        for key in toRemove {
            if let entry = entries.removeValue(forKey: key) {
                totalBytes -= entry.byteSize
            }
        }
    }
}
