// CorpusContentEngine+ApplyChange.swift
// Applies one content change or queue job directly.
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
    /// Apply one change (typically drained from a queue job). The stale
    /// gate: an upsert whose (revision, digest) mismatches the CURRENT
    /// record throws `staleRevision` and advances NOTHING.
    public func applyChange(
        _ change: CorpusContentChange, cursor: String?, now: Date
    ) async throws {
        try validate(id: change.id)
        switch change {
        case .upsert(let id, let revision, let digest):
            guard let record = try await source.record(for: id) else {
                throw CorpusKitError.staleRevision(
                    "upsert for \(id) rev \(revision): the ID no longer resolves — "
                    + "the remove change will clear it")
            }
            guard record.revision == revision, record.digest == digest else {
                Intellectus.report(.metric(
                    name: "corpus.content.stale_rejected", value: 1.0,
                    tags: ["kit": "CorpusKit"], ts: Date().timeIntervalSince1970))
                throw CorpusKitError.staleRevision(
                    "upsert for \(id) rev \(revision) does not match the current "
                    + "record rev \(record.revision) — stale job rejected without checkpoint advance")
            }
            try await index(record: record, appliedCursor: cursor, force: false, now: now)
            // Post-ingest settle (direct path): the queue-idle guard makes
            // this a no-op when applyChange runs as a per-job drain entry
            // (the batch is in-flight) — see settleYoungBasisIfGrown.
            try await settleYoungBasisIfGrown(now: now, requireIdleInFlight: true)
        case .remove(let id, _):
            try await clearDerivedState(id: id, now: now)
            Intellectus.report(.metric(
                name: "corpus.content.removed", value: 1.0,
                tags: ["kit": "CorpusKit"], ts: Date().timeIntervalSince1970))
        }
        if let cursor {
            try await advanceFeedCursor(cursor, now: now)
        }
    }

    /// Process one queue job payload — the drain-worker entry point.
    public func processJob(_ job: ContentIndexJob, now: Date) async throws {
        switch job.kind {
        case .upsert:
            guard let digest = job.digest else {
                throw CorpusKitError.invalidConfiguration(
                    "upsert job for \(job.contentID) carries no digest")
            }
            try await applyChange(
                .upsert(id: job.contentID, revision: job.revision, digest: digest),
                cursor: job.cursor, now: now)
        case .remove:
            try await applyChange(
                .remove(id: job.contentID, revision: job.revision),
                cursor: job.cursor, now: now)
        }
    }
}
