// PersistenceKitBackend+Watch.swift
//
// The observer-woken watch loop.

import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Substrate primitives (SimHash, Hamming, HLC, and the rest) live in
// SubstrateTypes, SubstrateKernel, and SubstrateML. The inventory is in
// docs/engineering/HARNESS_REFERENCE.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes
import PersistenceKit

extension PersistenceKitBackend {
    // MARK: - watch (SPEC B-3 / observer wake)

    public func watch(
        handler: @escaping @Sendable (Job, SessionID) async throws -> Void
    ) async throws {
        // Cancellation (SPEC B-3): a CancellationError that reaches here while
        // this Task is cancelled is the normal end of the watch, so `watch`
        // returns. It typically comes from the handler awaiting a cancellable
        // call such as `Task.sleep`. Every other error propagates, including a
        // CancellationError raised while the Task is NOT cancelled: that one is
        // the handler's own error, not a stop request.
        do {
            try await watchUntilCancelledOrFailed(handler: handler)
        } catch is CancellationError where Task.isCancelled {
            return
        }
    }

    /// The watch loop behind `watch`: rethrows every error, cancellation included.
    private func watchUntilCancelledOrFailed(
        handler: @escaping @Sendable (Job, SessionID) async throws -> Void
    ) async throws {
        let stream = storage.observer.observe(
            table: queueKitTableName, events: [.insert])
        // Drain anything already present BEFORE awaiting events, so a job
        // enqueued between mount and this subscription is not stranded as status
        // "new" (its insert event predates the observe() above and would otherwise be lost).
        try await Self.drainUntilEmpty(self, handler)
        for await _ in stream {
            try await Self.drainUntilEmpty(self, handler)
        }
    }

    private static func drainUntilEmpty(
        _ backend: PersistenceKitBackend,
        _ handler: @escaping @Sendable (Job, SessionID) async throws -> Void
    ) async throws {
        while true {
            guard let batch = try await backend.claimIfOpen(
                stream: nil, limit: QueueClaim.defaultBatchLimit)
            else {
                try await Task.sleep(for: QueueClaim.gateRetryInterval)
                continue
            }
            if batch.isEmpty { return }
            for pair in batch {
                try await handler(pair.0, pair.1)
            }
        }
    }
}
