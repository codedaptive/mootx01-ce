// CorpusContentEngine+PrepareQueueJob.swift
// Prepares one queue job off the actor before its batch commits.
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import SynapseKit
import Synchronization

extension CorpusContentEngine {
    /// Queue-only preparation seam. Derived rows and provider coverage are
    /// written in their normal order, while final content/cursor checkpoints
    /// are returned for an atomic batch commit with maintained counts.
    func prepareQueueJob(
        _ job: ContentIndexJob, now: Date, contentAlreadyPrepared: Bool
    ) async throws -> (
        checkpoints: [CorpusIndexState],
        countsUpdate: (
            contentID: String, revision: Int64, digest: String, text: String
        )?
    ) {
        if countsReloadRequired {
            try await reloadCountsFromStorage()
            countsReloadRequired = false
        }
        try validate(id: job.contentID)
        var checkpoints: [CorpusIndexState] = []
        var countsUpdate: (
            contentID: String, revision: Int64, digest: String, text: String
        )?
        switch job.kind {
        case .upsert:
            guard let digest = job.digest else {
                throw CorpusKitError.invalidConfiguration(
                    "upsert job for \(job.contentID) carries no digest")
            }
            guard let record = try await source.record(for: job.contentID) else {
                throw CorpusKitError.staleRevision(
                    "upsert for \(job.contentID) rev \(job.revision): the ID no longer resolves — "
                    + "the remove change will clear it")
            }
            guard record.revision == job.revision, record.digest == digest else {
                throw CorpusKitError.staleRevision(
                    "upsert for \(job.contentID) rev \(job.revision) does not match the current "
                    + "record rev \(record.revision) — stale job rejected without checkpoint advance")
            }
            if !contentAlreadyPrepared,
               let checkpoint = try await prepareIndex(
                record: record, appliedCursor: job.cursor, force: false, now: now,
                slotScope: .all, passHeld: false)
            {
                checkpoints.append(checkpoint)
                // Every newly prepared revision reaches the durable-reference
                // admission authority at batch close. That authority decides
                // whether this is a new identity, an idempotent replay, or a
                // changed digest whose novel vocabulary must advance the
                // governor anchor without incrementing the document anchor.
                countsUpdate = (record.id, record.revision, record.digest, record.text)
            }
        case .remove:
            try await clearDerivedState(id: job.contentID, now: now)
        }
        if let cursor = job.cursor {
            checkpoints.append(CorpusIndexState(
                contentID: Self.feedCursorRowID, revision: 0, digest: "",
                indexVersion: Self.indexVersion, appliedCursor: cursor, updatedAt: now,
                operationalBitmap: feedCursorBitmap))
        }
        return (checkpoints, countsUpdate)
    }
}
