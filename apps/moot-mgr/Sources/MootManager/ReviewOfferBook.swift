// ReviewOfferBook.swift
//
// The review offers `HTTPReadAPI` holds between a session read and the writes
// that act on it: at most one per review kind, the latest session read for
// that kind. Lock-guarded like `RunningFlag`, so it is safe to share.
//
// A write may change what any session offered, so a session read that overlaps
// a write must not record its offer: a read takes the generation when it
// starts (none while a write is in flight), every write starts a new
// generation, and a read records only if no write is in flight and the
// generation has not moved since it started.

import Foundation

/// The latest `ReviewOffer` per review kind, with the write generation and the
/// count of writes in flight that decide whether a read may record.
final class ReviewOfferBook: @unchecked Sendable {
    private let lock = NSLock()
    private var offers: [String: ReviewOffer] = [:]
    private var generation = 0
    private var writesInFlight = 0

    /// The generation a session read starts in; nil while a write is in flight,
    /// so that read can record nothing.
    func readStart() -> Int? {
        lock.lock(); defer { lock.unlock() }
        return writesInFlight == 0 ? generation : nil
    }

    /// Make `session`'s offer the one for `kind`, replacing any earlier one,
    /// only when `readAt` is non-nil, no write is in flight and no write has
    /// begun since the read started at `readAt`.
    func record(kind: String, session: ReviewSessionPayload, readAt: Int?) {
        let offer = ReviewOffer(session: session)
        lock.lock(); defer { lock.unlock() }
        guard let readAt, writesInFlight == 0, generation == readAt else { return }
        offers[kind] = offer
    }

    /// The offer whose session id is `sessionId`, if one is held.
    func offer(forSession sessionId: String) -> ReviewOffer? {
        lock.lock(); defer { lock.unlock() }
        return offers.values.first { $0.sessionId == sessionId }
    }

    /// Start a write: drop every offer, start a new generation and count one
    /// more write in flight.
    func beginWrite() {
        lock.lock(); defer { lock.unlock() }
        offers.removeAll()
        generation += 1
        writesInFlight += 1
    }

    /// End a write: count one fewer write in flight, never fewer than zero.
    func endWrite() {
        lock.lock(); defer { lock.unlock() }
        writesInFlight = max(0, writesInFlight - 1)
    }

    /// Drop `kind`'s offer under the rule `record` keeps: only when `readAt` is
    /// non-nil, no write is in flight and no write has begun since the read
    /// started at `readAt`, so a read that overlapped a write never drops the
    /// offer a later read recorded.
    func clear(kind: String, readAt: Int?) {
        lock.lock(); defer { lock.unlock() }
        guard let readAt, writesInFlight == 0, generation == readAt else { return }
        offers[kind] = nil
    }
}
