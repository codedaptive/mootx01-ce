// SensitivityOutboundTests+ScriptedObserver.swift
//
// The scripted upstream of SensitivityOutboundTests: an observer the test feeds and finishes.

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
@testable import LocusKit

extension SensitivityOutboundTests {
    // MARK: - The scripted upstream

    /// An observer whose `observe(table:events:)` returns the next upstream queued
    /// for that table, or an already-finished one when none is queued. It keeps
    /// every continuation it hands out, so an upstream ends only when the test
    /// finishes it.
    final class ScriptedObserver: StorageObserver {
        private struct Queues: Sendable {
            var upstreams: [String: [AsyncStream<TableChange>]] = [:]
            var feeds: [AsyncStream<TableChange>.Continuation] = []
        }
        private let queues = OSAllocatedUnfairLock(initialState: Queues())

        /// Queue an upstream for the next `observe(table:)`. Finishing the
        /// continuation ends that upstream.
        @discardableResult
        func feed(_ table: String) -> AsyncStream<TableChange>.Continuation {
            let (stream, continuation) = AsyncStream<TableChange>.makeStream(bufferingPolicy: .unbounded)
            queues.withLock {
                $0.upstreams[table, default: []].append(stream)
                $0.feeds.append(continuation)
            }
            return continuation
        }

        func observe(table: String, events: Set<StorageEvent>) -> AsyncStream<TableChange> {
            let queued = queues.withLock { state -> AsyncStream<TableChange>? in
                guard var list = state.upstreams[table], !list.isEmpty else { return nil }
                let first = list.removeFirst()
                state.upstreams[table] = list
                return first
            }
            return queued ?? AsyncStream { $0.finish() }
        }

        func observeBlobs() -> AsyncStream<BlobChange> { AsyncStream { $0.finish() } }
    }
}
