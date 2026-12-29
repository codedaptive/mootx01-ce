// ObserverRegistry+DirtyChain.swift
//
// Dirty-chain subscriptions on ObserverRegistry.

import Foundation
import PersistenceKit

extension ObserverRegistry {
    /// Record a dirty-chain subscription and return its stream. Synchronous.
    func registerDirtyChain() -> AsyncStream<DirtyChainEvent> {
        let id = UUID()
        let (stream, continuation) = AsyncStream<DirtyChainEvent>.makeStream(bufferingPolicy: .unbounded)
        lock.lock()
        dirtyChainSubs[id] = DirtyChainSubscription(id: id, continuation: continuation)
        lock.unlock()
        continuation.onTermination = { [weak self] _ in
            self?.removeDirtyChainSub(id: id)
        }
        return stream
    }

    private func removeDirtyChainSub(id: UUID) {
        lock.lock()
        dirtyChainSubs.removeValue(forKey: id)
        lock.unlock()
    }

    private func allDirtyChainSubscriptions() -> [DirtyChainSubscription] {
        lock.lock()
        defer { lock.unlock() }
        return Array(dirtyChainSubs.values)
    }

    /// Deliver `event` to every dirty-chain subscription.
    func notifyDirtyChain(_ event: DirtyChainEvent) async {
        for sub in allDirtyChainSubscriptions() {
            sub.continuation.yield(event)
        }
    }
}
