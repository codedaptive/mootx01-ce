import Foundation

/// Thread-safe cache mapping chunk UUIDs to their Merkle containment
/// parent chain. Populated by BundleStore.insert before each
/// HashingRowStore write so the synchronous HashParentChainProvider
/// callback can look up the corpus-level parent without async I/O.
final class ParentChainCache: @unchecked Sendable {
    private var cache: [UUID: (parent: UUID, grandparent: UUID)] = [:]
    private let lock = NSLock()

    func set(_ key: UUID, parent: UUID, grandparent: UUID) {
        lock.lock()
        cache[key] = (parent, grandparent)
        lock.unlock()
    }

    func get(_ key: UUID) -> (parentNodeId: UUID, grandparentNodeId: UUID)? {
        lock.lock()
        defer { lock.unlock() }
        guard let entry = cache[key] else { return nil }
        return (parentNodeId: entry.parent, grandparentNodeId: entry.grandparent)
    }

    func clear() {
        lock.lock()
        cache.removeAll()
        lock.unlock()
    }
}
