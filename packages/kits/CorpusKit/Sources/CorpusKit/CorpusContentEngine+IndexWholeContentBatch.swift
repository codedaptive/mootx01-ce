// CorpusContentEngine+IndexWholeContentBatch.swift
// One function of 138 lines (144 with its doc comment); with the module imports the file passes 150 lines.
// It stays whole under the small-files conversion's no-logic-change rule.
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
    /// Shared whole-content compute-parallel/write-serial kernel. Migration
    /// selects only stateless slots without forcing existing checkpoints;
    /// full reindex selects every published slot and forces representation
    /// replacement after retraining. Passage replacement deliberately stays
    /// on the serial `prepareIndex` path because it also mutates range rows.
    /// `onlyModelIDs` is applied per record as `settleSlotFilter` says.
    func indexWholeContentBatch(
        ids: [CorpusContentID], now: Date, parallelism: Int?,
        slotScope: SlotScope, laneScope: LaneScope = .all, force: Bool,
        onlyModelIDs: Set<String>? = nil
    ) async throws -> Int {
        guard !ids.isEmpty else { return 0 }
        guard case .wholeContent = configuration.indexUnit else {
            throw CorpusKitError.invalidConfiguration(
                "whole-content batch indexing requires the wholeContent index unit")
        }
        let desiredClaims = try await registerDesiredClaims(now: now)

        // Load the batch's records in one source read: an attached source
        // answers one indexed query per chunk of ids. The map holds exactly
        // the records `record(for:)` answers.
        let resolved = try await source.records(for: ids)
        var records: [CorpusContentRecord] = []
        records.reserveCapacity(ids.count)
        for id in ids {
            try validate(id: id)
            guard let record = resolved[id] else {
                try await clearDerivedState(id: id, now: now)
                continue
            }
            if !force,
               let existing = try await indexState.state(for: id),
               !existing.isRemoved,
               existing.revision == record.revision,
               existing.digest == record.digest,
               existing.indexVersion == Self.indexVersion {
                continue
            }
            records.append(record)
        }
        guard !records.isEmpty else { return 0 }

        // Coverage gate (non-forced, or a settle): pre-fetch per-slot covered IDs so
        // embedQueueRecords can skip (record, slot) pairs already current under the
        // active basis digest. Forced reindex bypasses this — a retrain changes the
        // basis digest, making prior coverage rows stale by definition. A
        // settle's forced pass gates only the slots it does not retrain, as
        // `settleCoverage` says, and sets their bits through `carried`.
        var coveredBySlot: [String: Set<CorpusContentID>] = [:]
        var carried: [CorpusContentID: Int64] = [:]
        if force, let onlyModelIDs {
            (coveredBySlot, carried) = try await settleCoverage(onlyModelIDs: onlyModelIDs, records: records)
        } else if !force {
            for slot in slots {
                guard slot.basisDigest != Self.untrainedDigest else { continue }
                let covered = try await coverageStore.coveredContentIDs(
                    modelID: slot.provider.modelID, basisDigest: slot.basisDigest)
                coveredBySlot[slot.provider.modelID] = covered
            }
        }

        // Delegate the bounded parallel embed phase to the shared kernel,
        // which also services the queue drain path.
        let cap = max(1, parallelism ?? ProcessInfo.processInfo.activeProcessorCount)
        let embedStarted = ContinuousClock.now
        let prepared = try await embedQueueRecords(
            records, desiredClaims: desiredClaims, slotScope: slotScope, laneScope: laneScope,
            coveredBySlot: coveredBySlot, cap: cap)
        batchEmbedTime += ContinuousClock.now - embedStarted
        let writeStarted = ContinuousClock.now

        // ONE storage transaction per slice of `writeTransactionRecords`
        // records carries every durable write of that slice, in the order
        // BM25 postings -> vector rows -> coverage rows -> index-state
        // checkpoints. The transaction is what makes a crash resumable: a
        // record's checkpoint (and its coverage row, which names the basis
        // digest its vectors were computed under) becomes visible only
        // together with that record's vectors, so a record the pass had not
        // finished keeps its old checkpoint and coverage and is redone on the
        // next pass. It is also what makes the pass cheap: one commit per
        // slice, not a fsync-bearing commit per vector row and per BM25 term.
        // The slice bounds the WAL: a re-embed chunk is 20,000 records, and one
        // transaction of all of it would hold hundreds of MB that no checkpoint
        // can fold until it commits. A drain batch is smaller than a slice and
        // still commits once.
        //
        // Dense-only lane: BM25 IDF weights are unchanged by a basis retrain;
        // the BM25 write is skipped to preserve existing postings intact.
        let batchIndex = invertedIndex
        let vectors = vectorStore
        let coverage = coverageStore
        let states = indexState
        let writeAll = laneScope == .all
        for start in stride(from: 0, to: prepared.count, by: Self.writeTransactionRecords) {
            let slice = prepared[start..<min(start + Self.writeTransactionRecords, prepared.count)]
            let batchItems = writeAll ? slice.map { (id: $0.record.id, tokens: $0.tokens) } : []
            let vectorRows = slice.flatMap(\.vectorRows)
            let allCovered = slice.flatMap(\.covered)
            // Each checkpoint folds only its own record's coverage entries
            // (`item.covered`); folding the slice-wide list per record would be
            // quadratic in the slice size.
            let checkpoints = slice.map { item in
                CorpusIndexState(
                    contentID: item.record.id,
                    revision: item.record.revision,
                    digest: item.record.digest,
                    indexVersion: Self.indexVersion,
                    appliedCursor: nil,
                    updatedAt: now,
                    operationalBitmap: checkpointBitmap(
                        record: item.record, covered: item.covered, carried: carried[item.record.id] ?? 0))
            }
            await batchIndex.beginWrites()
            do {
                let committed = try await storage.transaction(isolation: .serializable) { txn in
                    var changes = [KeywordPostingsChange]()
                    for item in batchItems {
                        changes.append(try await batchIndex.index(
                            itemID: item.id, tokens: item.tokens, into: txn.rowStore))
                    }
                    if !vectorRows.isEmpty {
                        try await vectors.addPayloads(vectorRows, into: txn.rowStore)
                    }
                    try await coverage.markCovered(allCovered, now: now, into: txn.rowStore)
                    for checkpoint in checkpoints {
                        try await states.advance(checkpoint, into: txn.rowStore)
                    }
                    return changes
                }
                await batchIndex.commitWrites(committed)
            } catch {
                await batchIndex.abandonWrites()
                throw error
            }
        }
        batchWriteTime += ContinuousClock.now - writeStarted
        if force {
            // Emits this metric once per completed record.
            for _ in prepared {
                Intellectus.report(.metric(
                    name: "corpus.content.indexed", value: 1.0,
                    tags: ["kit": "CorpusKit"], ts: Date().timeIntervalSince1970))
            }
        }
        return prepared.count
    }
}
