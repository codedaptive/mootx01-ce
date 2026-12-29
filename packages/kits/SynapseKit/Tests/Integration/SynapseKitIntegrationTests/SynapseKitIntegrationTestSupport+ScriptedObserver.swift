// SynapseKitIntegrationTestSupport+ScriptedObserver.swift
//
// Shared resident recovery: the observer whose changes come from a `ChangeFeed`
// (SynapseKitIntegrationTestSupport+ChangeFeed.swift).

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
@testable import SynapseKit

/// Forwards PersistenceKit's own `vectors` change stream. Subscribers see it only
/// through `feed`; the script reads every change through `changes(untilItem:)`.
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

    func observe(table: String, events: Set<StorageEvent>) -> AsyncStream<TableChange> {
        table == "vectors" ? feed.subscribe(events: events) : backing.observe(table: table, events: events)
    }

    func observeBlobs() -> AsyncStream<BlobChange> {
        backing.observeBlobs()
    }
}
