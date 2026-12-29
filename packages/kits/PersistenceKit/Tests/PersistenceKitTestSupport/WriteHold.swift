// WriteHold.swift

import Foundation
import PersistenceKit

// MARK: - WriteHold

/// Holds the first write to one table until the test releases it.
///
/// Used to keep a kit's transaction block open at a known point: the block's
/// first write to `table` (through the decorator's `rowStore`) parks inside
/// `pass`, the test sees `reached`, makes a write from another task, checks
/// that write is held, then calls `release`. With `failAfterRelease`, the
/// held write throws `WriteHold.Failure` after release, so the kit's block
/// fails and its transaction rolls back. Later writes pass straight through.
public actor WriteHold {
    /// The error a failing hold throws into the held write.
    public struct Failure: Error, Sendable {}

    private let table: String
    private let failAfterRelease: Bool
    private var used = false
    private var reached = false
    private var released = false
    private var reachedWaiters: [CheckedContinuation<Void, Never>] = []
    private var releaseWaiters: [CheckedContinuation<Void, Never>] = []

    public init(table: String, failAfterRelease: Bool) {
        self.table = table
        self.failAfterRelease = failAfterRelease
    }

    /// Called by the decorator before every write; parks the first write to
    /// the held table.
    func pass(table: String) async throws {
        guard table == self.table, !used else { return }
        used = true
        reached = true
        reachedWaiters.forEach { $0.resume() }
        reachedWaiters.removeAll()
        if !released { await withCheckedContinuation { releaseWaiters.append($0) } }
        if failAfterRelease { throw Failure() }
    }

    /// Wait until a write has parked in the hold.
    public func waitUntilReached() async {
        if reached { return }
        await withCheckedContinuation { reachedWaiters.append($0) }
    }

    /// Let the parked write continue (or fail).
    public func release() {
        released = true
        releaseWaiters.forEach { $0.resume() }
        releaseWaiters.removeAll()
    }
}
