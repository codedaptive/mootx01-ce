// CorpusContentEngine+IndexScopes.swift
// Slot and lane scopes and the direct index entry point.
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
    /// Which slots an indexing pass embeds.
    ///   - `.all`: all configured slots (ordinary ingest and reindex).
    ///   - `.statelessOnly`: BM25 + checkpoints + stateless-slot vectors only;
    ///     trainable slots are deferred to the train + backfill phases (migration path).
    ///   - `.slot(String)`: exactly one provider by model ID — used when one
    ///     drifted provider does not warrant a full multi-slot retrain.
    enum SlotScope: Sendable, Equatable { case all, statelessOnly, slot(String) }

    /// Which vector lanes an indexing pass writes.
    ///   - `.all`: BM25, binary (Hamming), and dense (float) lanes (ordinary path).
    ///   - `.dense`: float-vector lane only — used for basis-only retrains where
    ///     distributional weights changed but BM25 IDF and binary fingerprints are
    ///     unchanged. Skips BM25 write, binary rows, and non-trainable slots (whose
    ///     vectors are item-local and basis-invariant).
    public enum LaneScope: Sendable, Equatable { case all, dense }

    func index(
        record: CorpusContentRecord, appliedCursor: String?, force: Bool, now: Date,
        slotScope: SlotScope = .all
    ) async throws {
        if let checkpoint = try await prepareIndex(
            record: record, appliedCursor: appliedCursor, force: force, now: now,
            slotScope: slotScope, passHeld: false
        ) {
            try await commitDirectIndex(record: record, checkpoint: checkpoint, now: now)
        }
    }
}
