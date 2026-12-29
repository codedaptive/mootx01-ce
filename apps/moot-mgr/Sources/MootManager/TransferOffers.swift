// TransferOffers.swift
//
// The transfer ids `HTTPReadAPI` holds between a read and the routes that act
// on it: per `TransferOfferKey`, the ids the latest read or write offered.
// Lock-guarded like `ReviewOfferBook`, so it is safe to share.
//
// A write (an execute or a cancel) may change what any read offered, so a read
// that overlaps a write must not record: a read takes the generation when it
// starts (none while a write is in flight), every write starts a new
// generation, and a read records only if no write is in flight and the
// generation has not moved since it started. A write records the ids its own
// reply offers only when no later write began.

import Foundation

/// The latest offered ids per key, with the write generation and the count of
/// writes in flight that decide whether a read or a write may record.
final class TransferOffers: @unchecked Sendable {
    private let lock = NSLock()
    private var ids: [TransferOfferKey: Set<String>] = [:]
    private var generation = 0
    private var writesInFlight = 0

    /// The generation a read starts in; nil while a write is in flight, so
    /// that read can record nothing.
    func readStart() -> Int? {
        lock.lock(); defer { lock.unlock() }
        return writesInFlight == 0 ? generation : nil
    }

    /// Make `ids` the offer for `key`, replacing any earlier one, only when
    /// `readAt` is non-nil, no write is in flight and no write has begun since
    /// the read started at `readAt`.
    func record(_ key: TransferOfferKey, ids: Set<String>, readAt: Int?) {
        lock.lock(); defer { lock.unlock() }
        guard let readAt, writesInFlight == 0, generation == readAt else { return }
        self.ids[key] = ids
    }

    /// Whether the latest offer for `key` holds `id`.
    func offers(_ key: TransferOfferKey, _ id: String) -> Bool {
        lock.lock(); defer { lock.unlock() }
        return ids[key]?.contains(id) == true
    }

    /// Start a write: drop every offer, start a new generation and count one
    /// more write in flight. Returns the new generation.
    func beginWrite() -> Int {
        lock.lock(); defer { lock.unlock() }
        ids.removeAll()
        generation += 1
        writesInFlight += 1
        return generation
    }

    /// End a write: count one fewer write in flight, never fewer than zero, and
    /// make `ids` the offer for `key` only when no write has begun since this
    /// one started at `startedAt`.
    func endWrite(recording key: TransferOfferKey, ids: Set<String>, startedAt: Int) {
        lock.lock(); defer { lock.unlock() }
        writesInFlight = max(0, writesInFlight - 1)
        guard generation == startedAt else { return }
        self.ids[key] = ids
    }
}
