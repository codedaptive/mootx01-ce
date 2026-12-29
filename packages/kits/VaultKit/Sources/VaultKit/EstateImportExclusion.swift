import Foundation
import Synchronization

/// A per-estate async exclusion: at most one import holds an estate at a time. An import
/// holds it for its write window and again for its tail (the receipt); its encode enqueue
/// runs between those holds without it.
///
/// The key is the estate's UUID, not its `EstateHandle`: the handle's synthesized `Hashable`
/// also covers its zoom window and name fields, so two handles of one estate would get two
/// locks and two imports would run into it at once.
///
/// Waiters suspend on a continuation; no thread blocks. The mutex guards only the
/// bookkeeping and is never held across a suspension. Waiters are served in the order they
/// called `acquire` or `acquireIgnoringCancellation`, so an import that has waited longest
/// goes next and none starves behind later callers.
///
/// The exclusion is not reentrant: a holder that acquires the same estate again waits on
/// itself forever. The import paths never re-enter: each hold is taken and released by one
/// function, and the functions it calls assume it is held. An import `progress` callback runs
/// under it, so it must not start an import into the same estate and wait for that import.
final class EstateImportExclusion: Sendable {
    /// The one process-wide instance every import entry point uses.
    ///
    /// `VaultBridge`, `PalaceBridge` and `JsonImportBridge` are short-lived structs built per
    /// caller, so the exclusion cannot live in them: two bridges built for one estate must
    /// still see each other's hold.
    static let shared = EstateImportExclusion()

    /// One suspended `acquire` call, identified so its cancellation can find and remove it.
    private struct Waiter {
        let id: UInt64
        let continuation: CheckedContinuation<Void, any Error>
    }

    /// Bookkeeping: an estate is held exactly while it has an entry; the entry lists its
    /// waiters, oldest first. A freed estate's entry is removed so the map does not grow
    /// with every estate ever imported into.
    private struct State {
        var nextWaiterID: UInt64 = 0
        var queues: [UUID: [Waiter]] = [:]
    }

    private let state = Mutex(State())

    /// Makes an exclusion with no estate held. Import entry points use `shared`; tests make
    /// their own instance.
    init() {}

    /// Takes the exclusion for `estate`, suspending until every earlier caller has released it.
    ///
    /// Throws `CancellationError` when the calling task is cancelled before or while it
    /// waits; the caller then does not hold the exclusion and the waiters behind it keep
    /// their place. When a release hands the exclusion over at the same moment the waiter is
    /// cancelled, the hand-over wins: `acquire` returns normally and the caller holds it.
    func acquire(_ estate: UUID) async throws {
        let id = nextWaiterID()
        try await withTaskCancellationHandler {
            try await wait(estate, id, refusingCancelled: true)
        } onCancel: {
            removeWaiter(id, from: estate)?.resume(throwing: CancellationError())
        }
    }

    /// Takes the exclusion for `estate` in the same FIFO order as `acquire`, but a cancelled
    /// task neither throws nor leaves the queue: it waits its turn and then holds the exclusion.
    ///
    /// It is for work that must run after an import's writes have landed. It is `throws` only
    /// because it shares the waiting path with `acquire`; it never throws.
    func acquireIgnoringCancellation(_ estate: UUID) async throws {
        try await wait(estate, nextWaiterID(), refusingCancelled: false)
    }

    /// Gives up the exclusion for `estate`: hands it straight to the oldest waiter, or frees
    /// the estate when nobody waits. Called only by the current holder.
    func release(_ estate: UUID) {
        let next = state.withLock { state -> CheckedContinuation<Void, any Error>? in
            guard var queue = state.queues[estate] else { return nil }
            guard !queue.isEmpty else {
                state.queues[estate] = nil
                return nil
            }
            let oldest = queue.removeFirst()
            state.queues[estate] = queue
            return oldest.continuation
        }
        next?.resume()
    }

    /// The number of callers waiting on `estate`, or nil when nobody holds it. Tests use it
    /// to know a waiter has queued before they start the next one.
    func waiterCount(_ estate: UUID) -> Int? {
        state.withLock { $0.queues[estate]?.count }
    }

    /// A fresh waiter id, unique within this exclusion.
    private func nextWaiterID() -> UInt64 {
        state.withLock { state in
            state.nextWaiterID &+= 1
            return state.nextWaiterID
        }
    }

    /// Suspends until the waiter `id` holds `estate`, or until `enqueue` refuses it.
    private func wait(_ estate: UUID, _ id: UInt64, refusingCancelled: Bool) async throws {
        try await withCheckedThrowingContinuation { continuation in
            let waiter = Waiter(id: id, continuation: continuation)
            if let outcome = enqueue(estate, waiter, refusingCancelled: refusingCancelled) {
                continuation.resume(with: outcome)
            }
        }
    }

    /// Takes a free estate, queues the waiter behind a held one, or, when `refusingCancelled`,
    /// refuses a cancelled task. Returns the outcome to resume with now, or nil when queued.
    ///
    /// The cancellation check sits under the lock: a cancellation handler that ran before the
    /// waiter was queued found nothing to remove, so this check is what makes it throw.
    private func enqueue(
        _ estate: UUID,
        _ waiter: Waiter,
        refusingCancelled: Bool
    ) -> Result<Void, any Error>? {
        state.withLock { state in
            if refusingCancelled && Task.isCancelled { return .failure(CancellationError()) }
            guard state.queues[estate] != nil else {
                state.queues[estate] = []
                return .success(())
            }
            state.queues[estate]?.append(waiter)
            return nil
        }
    }

    /// Removes a still-queued waiter and returns its continuation, or nil when a release has
    /// already handed it the exclusion (or it was never queued).
    private func removeWaiter(_ id: UInt64, from estate: UUID) -> CheckedContinuation<Void, any Error>? {
        state.withLock { state in
            guard let index = state.queues[estate]?.firstIndex(where: { $0.id == id }) else { return nil }
            return state.queues[estate]?.remove(at: index).continuation
        }
    }
}
