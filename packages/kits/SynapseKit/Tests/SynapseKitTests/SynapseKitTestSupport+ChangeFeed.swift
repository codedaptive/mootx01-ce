// SynapseKitTestSupport+ChangeFeed.swift
//
// Shared resident recovery: the subscriber fan-out and its pulls.

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

/// The subscriber fan-out behind `ScriptedObserver`. Holding queues changes for
/// subscribers, while `accepted` shows every change to the script.
final class ChangeFeed: @unchecked Sendable {
    private struct Subscriber {
        let events: Set<StorageEvent>
        let continuation: AsyncStream<TableChange>.Continuation
    }

    let accepted: AsyncStream<TableChange>
    private let acceptedContinuation: AsyncStream<TableChange>.Continuation
    private let lock = NSLock()
    private var subscribers: [UUID: Subscriber] = [:]
    private var holding = false
    private var held: [TableChange] = []
    private var replayed = 0
    private var handledLatches: [String: RecoveryLatch] = [:]

    init() {
        let (stream, continuation) = AsyncStream<TableChange>.makeStream()
        accepted = stream
        acceptedContinuation = continuation
    }

    var subscriberCount: Int {
        lock.withLock { subscribers.count }
    }

    var replayedDeliveries: Int {
        lock.withLock { replayed }
    }

    /// The subscriber's stream. Its consumer's requests are reported through
    /// `handledLatch`, so a test can see what the consumer has finished handling.
    func subscribe(events: Set<StorageEvent>) -> AsyncStream<TableChange> {
        let id = UUID()
        let (stream, continuation) = AsyncStream<TableChange>.makeStream()
        lock.withLock {
            subscribers[id] = Subscriber(events: events, continuation: continuation)
        }
        let pull = SubscriberPull(stream.makeAsyncIterator(), feed: self)
        return AsyncStream(unfolding: { await pull.next() })
    }

    /// Raised once the subscriber has finished handling the first change to `item`.
    func handledLatch(for item: String) -> RecoveryLatch {
        lock.withLock { () -> RecoveryLatch in
            if let latch = handledLatches[item] { return latch }
            let latch = RecoveryLatch()
            handledLatches[item] = latch
            return latch
        }
    }

    fileprivate func markHandled(_ change: TableChange) {
        guard let item = change.itemID else { return }
        handledLatch(for: item).raise()
    }

    func accept(_ change: TableChange) {
        acceptedContinuation.yield(change)
        lock.withLock {
            if holding {
                held.append(change)
            } else {
                fanOut(change)
            }
        }
    }

    func hold() {
        lock.withLock { holding = true }
    }

    func release() {
        lock.withLock {
            holding = false
            for change in held {
                fanOut(change)
            }
            held.removeAll()
        }
    }

    /// Delivers a change again, past the hold, to every subscriber that takes its event kind.
    func redeliver(_ change: TableChange) {
        lock.withLock { replayed += fanOut(change) }
    }

    /// Yields the change to each matching subscriber and returns how many it reached.
    @discardableResult
    private func fanOut(_ change: TableChange) -> Int {
        var reached = 0
        for subscriber in subscribers.values where subscriber.events.contains(change.event) {
            subscriber.continuation.yield(change)
            reached += 1
        }
        return reached
    }
}

/// Pulls one subscriber's stream. A pull follows the change it last returned, so
/// the subscriber has finished handling that change, and the feed reports it.
final class SubscriberPull: @unchecked Sendable {
    private var iterator: AsyncStream<TableChange>.Iterator
    private var lastReturned: TableChange?
    private let feed: ChangeFeed

    init(_ iterator: AsyncStream<TableChange>.Iterator, feed: ChangeFeed) {
        self.iterator = iterator
        self.feed = feed
    }

    func next() async -> TableChange? {
        if let lastReturned { feed.markHandled(lastReturned) }
        lastReturned = await iterator.next()
        return lastReturned
    }
}

extension TableChange {
    var itemID: String? {
        if case .text(let item)? = values?["item_id"] { return item }
        return nil
    }
}
