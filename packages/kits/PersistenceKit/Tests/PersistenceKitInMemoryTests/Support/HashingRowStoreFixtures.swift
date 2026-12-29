// HashingRowStoreFixtures.swift
//
// The dirty-chain event collector the HashingRowStoreTests parts share.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

/// Accumulator for dirty-chain events in tests. Actor isolation
/// satisfies Swift 6 strict concurrency without NSLock-in-async.
actor HashingRowStoreEventCollector {
    var events: [DirtyChainEvent] = []

    func append(_ event: DirtyChainEvent) {
        events.append(event)
    }

    var count: Int { events.count }
    var isEmpty: Bool { events.isEmpty }

    func get(_ index: Int) -> DirtyChainEvent {
        events[index]
    }
}
