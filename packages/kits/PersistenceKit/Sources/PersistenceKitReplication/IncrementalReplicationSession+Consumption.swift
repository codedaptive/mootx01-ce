// IncrementalReplicationSession+Consumption.swift
//
// Observer-consumption counter behind waitForConsumedChanges.

import Foundation

extension IncrementalReplicationSession {

    actor Consumption {
        private struct Waiter {
            let rows: Int
            let blobs: Int
            let continuation: CheckedContinuation<Bool, Never>
            let timer: Task<Void, Never>
        }

        private var rows = 0
        private var blobs = 0
        private var nextID = 0
        private var waiters: [Int: Waiter] = [:]

        func record(rows: Int = 0, blobs: Int = 0) {
            self.rows += rows
            self.blobs += blobs
            let ready = waiters.filter { $0.value.rows <= self.rows && $0.value.blobs <= self.blobs }.map(\.key)
            for id in ready { resolve(id, returning: true) }
        }

        func wait(rows: Int, blobs: Int, timeout: Duration) async -> Bool {
            let id = nextID
            nextID += 1
            return await withTaskCancellationHandler {
                await withCheckedContinuation { continuation in
                    // Checking and registration share this actor turn, so neither
                    // a consumption event nor cancellation can be lost between them.
                    if self.rows >= rows && self.blobs >= blobs {
                        continuation.resume(returning: true)
                    } else if Task.isCancelled {
                        continuation.resume(returning: false)
                    } else {
                        waiters[id] = Waiter(rows: rows, blobs: blobs, continuation: continuation,
                                             timer: expiry(of: id, after: timeout))
                    }
                }
            } onCancel: {
                Task { await self.resolve(id, returning: false) }
            }
        }

        private func resolve(_ id: Int, returning result: Bool) {
            guard let waiter = waiters.removeValue(forKey: id) else { return }
            waiter.timer.cancel()
            waiter.continuation.resume(returning: result)
        }

        private nonisolated func expiry(of id: Int, after timeout: Duration) -> Task<Void, Never> {
            Task {
                do { try await Task.sleep(for: timeout) } catch { return }
                await self.resolve(id, returning: false)
            }
        }
    }
}
