// CorpusContentEngine+BlockedContent.swift
//
// The drain's memory of content it gave up on. `noteBlockedContent` records a
// job the drain replied `.blocked` (retry budget spent, or a permanent
// refusal); `ingestBlockedOwed` and `ingestRefusedContent` read what is still
// owed, healing entries against the durable index state as they go.
//
// Tests: Tests/CorpusKitTests/ContentDrainBusyStoreTests.swift and
// ChunkClockRefusalTests.swift.

import Foundation

extension CorpusContentEngine {
    /// Remember that the queue job for `contentID` was replied `.blocked`.
    /// Called by the drain when a job's retry budget is spent on a non-busy
    /// failure (`refusal` nil), or when it met a permanent refusal and was
    /// blocked at once (`refusal` set); see `ingestBlockedOwed()` and
    /// `ingestRefusedContent()`.
    func noteBlockedContent(
        _ contentID: CorpusContentID, kind: ContentIndexJob.Kind, refusal: CorpusKitError?
    ) {
        blockedContent[contentID] = (kind: kind, refusal: refusal)
    }

    /// How many content records the drain gave up on (replied `.blocked`) and
    /// that still lack the index work the job owed.
    ///
    /// A `.blocked` reply is terminal: the job leaves both queue frontiers, so
    /// `ingestQueueDepth()` reads zero while the record has no index state.
    /// This is the count the queue cannot give. It reads the durable index
    /// state, so it heals itself: a record is no longer owed once an upsert is
    /// indexed at the source's current (revision, digest) — a later change, GLK's
    /// reindex sweep, anything — or once the content no longer exists; a
    /// blocked remove is owed until the index state shows the row removed.
    /// Healed entries are dropped from the memory as they are found.
    ///
    /// The memory lives as long as the engine: after a restart the set starts
    /// empty and the owed records are found by GLK's reindex sweep (`reindexMissing`) instead,
    /// which queues only records with no index state and no pending or claimed job.
    public func ingestBlockedOwed() async throws -> Int {
        try await settleBlockedContent().count
    }

    /// The content records whose queue job was blocked by a permanent refusal
    /// and that still owe their index work, by content ID, each with the
    /// structured refusal (today only `CorpusKitError.counterExhausted`). Such
    /// a job is replied `.blocked` on its first attempt and never retried.
    /// Healing is as for `ingestBlockedOwed()`: a record leaves the map once its
    /// index work is done, and the map starts empty after a restart. When the
    /// index state cannot be read, nothing can be judged healed, so the read
    /// throws the store error as `ingestBlockedOwed()` does; the recorded
    /// refusals are not returned unhealed.
    public func ingestRefusedContent() async throws -> [CorpusContentID: CorpusKitError] {
        let owed = try await settleBlockedContent()
        return Dictionary(uniqueKeysWithValues: owed.compactMap { entry in
            entry.refusal.map { (entry.contentID, $0) }
        })
    }

    /// Drop the blocked entries that no longer owe index work and return the
    /// ones that do, as (content ID, refusal) pairs.
    private func settleBlockedContent() async throws -> [(contentID: CorpusContentID, refusal: CorpusKitError?)] {
        var owed: [(contentID: CorpusContentID, refusal: CorpusKitError?)] = []
        for (contentID, entry) in blockedContent {
            let state = try await indexState.state(for: contentID)
            let isOwed: Bool
            switch entry.kind {
            case .upsert:
                if let record = try await source.record(for: contentID) {
                    isOwed = !(state.map {
                        !$0.isRemoved
                            && $0.revision == record.revision
                            && $0.digest == record.digest
                    } ?? false)
                } else {
                    // The content is gone: nothing is owed for it.
                    isOwed = false
                }
            case .remove:
                isOwed = state.map { !$0.isRemoved } ?? false
            }
            if isOwed {
                owed.append((contentID: contentID, refusal: entry.refusal))
            } else {
                blockedContent[contentID] = nil
            }
        }
        return owed
    }
}
