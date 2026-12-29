// SynapseKitTestSupport+ScriptedObserver.swift
//
// Shared resident recovery: the observer decorator.

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

// MARK: - Observer decorator

/// Forwards PersistenceKit's own `vectors` change stream. Subscribers see it only
/// through `feed`, which can hold, release and replay changes on a script.
final class ScriptedObserver: StorageObserver, @unchecked Sendable {
    private let backing: any StorageObserver
    private let feed: ChangeFeed
    private let pump: Task<Void, Never>

    init(backing: any StorageObserver) {
        let feed = ChangeFeed()
        let source = backing.observe(table: "vectors", events: [.insert, .update, .delete])
        self.backing = backing
        self.feed = feed
        self.pump = Task {
            for await change in source {
                feed.accept(change)
            }
        }
    }

    deinit {
        pump.cancel()
    }

    var subscriberCount: Int { feed.subscriberCount }

    /// Subscriber deliveries made by `redeliver`, one per subscriber reached.
    var replayedDeliveries: Int { feed.replayedDeliveries }

    func hold() { feed.hold() }

    func release() { feed.release() }

    func redeliver(_ change: TableChange) { feed.redeliver(change) }

    /// Every `vectors` change PersistenceKit delivered, in order, up to and including
    /// the first change to `item`. Consumed by the script, not by the code under test.
    func changes(untilItem item: String) async -> [TableChange] {
        var collected: [TableChange] = []
        for await change in feed.accepted {
            collected.append(change)
            if change.itemID == item { break }
        }
        return collected
    }

    /// Suspends until the store's subscriber has finished handling the first change
    /// to `item`. That is when it asks its stream for the change after it. The
    /// store must already be subscribed when the change commits.
    func handled(item: String) async {
        await feed.handledLatch(for: item).wait()
    }

    func observe(table: String, events: Set<StorageEvent>) -> AsyncStream<TableChange> {
        table == "vectors" ? feed.subscribe(events: events) : backing.observe(table: table, events: events)
    }

    func observeBlobs() -> AsyncStream<BlobChange> {
        backing.observeBlobs()
    }
}
