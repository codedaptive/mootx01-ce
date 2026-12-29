// CorpusContentEngine+TestHooks.swift
// Test seams: fault hooks, training decisions, index-state read counts, BM25
// query invocation counts and the re-embed chunk size override.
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
    /// Test seam for the backfill crash-boundary suites: phase marker the
    /// hook receives per batch.
    public enum BackfillFaultPhase: Sendable { case afterVectors, afterCoverage }

    public func _armBackfillFaultHook(
        _ hook: (@Sendable (BackfillFaultPhase, Int) throws -> Void)?
    ) {
        _backfillFaultHook = hook
    }

    public func _armTrainFault(afterModelID: String?) {
        _trainFaultAfterModelID = afterModelID
    }

    public func _armTrainFault(beforeCommitModelID: String?) {
        _trainFaultBeforeCommitModelID = beforeCommitModelID
    }

    /// Read the training decision recorded for `modelID` during the most recent
    /// training pass (`trainSlots`). Returns nil for slots that were skipped because
    /// the call was non-forced and the slot held an established basis (digest set,
    /// basis row present) whose counts restore would not miss — the drift gate
    /// owns WHEN such a retrain fires.
    /// Test seam — not for production use.
    public func _trainingPathDecision(for modelID: String) -> TrainingPathDecision? {
        _trainingPathDecisions[modelID]
    }

    /// Checkpoint-read statements the index-state store has issued (test seam:
    /// a drained batch reads its checkpoints in one batched statement).
    func _indexStateReadStatements() async -> Int {
        await indexState.stateReadStatementCount
    }

    /// Arm (or clear) the drain failure-injection hook (test seam).
    public func _armIngestFailureHook(_ hook: (@Sendable (String) throws -> Void)?) {
        _ingestFailureHook = hook
    }

    #if DEBUG
    /// Execution-boundary instrumentation; counts entry even for empty queries.
    public func _testBM25QueryInvocationCount() -> Int { _testBM25QueryInvocations }
    public func _testResetBM25QueryInvocationCount() { _testBM25QueryInvocations = 0 }
    #endif

    /// Override the re-embed chunk size. Test seam; production keeps the default.
    package func setReembedChunkSize(_ size: Int) {
        reembedChunkSize = max(1, size)
    }
}
