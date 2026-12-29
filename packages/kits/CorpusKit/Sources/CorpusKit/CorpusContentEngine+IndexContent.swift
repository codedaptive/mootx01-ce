// CorpusContentEngine+IndexContent.swift
// Index one content row, plain or structural, and a structural batch.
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
    // MARK: - Index one content row

    /// Index (or re-index) the CURRENT record for `id`, resolved from the
    /// source at work time. Returns true when live content was indexed,
    /// false when the ID no longer resolves (its derived state is cleared).
    @discardableResult
    public func indexContent(id: CorpusContentID, now: Date) async throws -> Bool {
        try validate(id: id)
        guard let record = try await source.record(for: id) else {
            try await clearDerivedState(id: id, now: now)
            return false
        }
        try await index(record: record, appliedCursor: nil, force: false, now: now)
        // Post-ingest settle (direct path): only when the queue is fully
        // idle — see settleYoungBasisIfGrown.
        try await settleYoungBasisIfGrown(now: now, requireIdleInFlight: true)
        return true
    }

    /// STRUCTURAL index for the migration's rebuild phase: BM25 postings,
    /// checkpoint, and STATELESS-slot vectors + coverage only. Trainable
    /// slots are deferred to `trainTrainableSlots` + the coverage backfill
    /// so the rebuild never triggers training and never double-writes.
    @discardableResult
    public func indexContentStructural(id: CorpusContentID, now: Date) async throws -> Bool {
        try validate(id: id)
        guard let record = try await source.record(for: id) else {
            try await clearDerivedState(id: id, now: now)
            return false
        }
        try await index(
            record: record, appliedCursor: nil, force: false, now: now,
            slotScope: .statelessOnly)
        return true
    }

    /// Migration rebuild kernel: resolve a bounded batch, perform the pure
    /// tokenization/stateless-embedding work concurrently, then publish BM25,
    /// vectors, coverage, and checkpoints through the engine's serial writer.
    /// Results are reassembled in input order, and checkpoints advance only
    /// after every derived row for the batch is durable. It does not alter
    /// provider math.
    @discardableResult
    public func indexContentStructuralBatch(
        ids: [CorpusContentID], now: Date, parallelism: Int? = nil
    ) async throws -> Int {
        guard !ids.isEmpty else { return 0 }
        guard configuration.mode == .attached,
              configuration.indexUnit == .wholeContent else {
            throw CorpusKitError.invalidConfiguration(
                "structural batch rebuild is available only to attached whole-content engines")
        }
        return try await indexWholeContentBatch(
            ids: ids, now: now, parallelism: parallelism,
            slotScope: .statelessOnly, force: false)
    }
}
