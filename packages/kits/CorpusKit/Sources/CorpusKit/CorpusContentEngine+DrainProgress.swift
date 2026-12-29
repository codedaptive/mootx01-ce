// CorpusContentEngine+DrainProgress.swift
// Process-local queue-drain progress ticks, read without waiting on the actor.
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
    /// Advance only for queue-drain work, never direct indexing or reindexing.
    nonisolated func noteIngestDrainProgress(_ count: UInt64 = 1) {
        ingestDrainProgress.withLock { $0.completed &+= count }
    }

    /// Invalidate all ticks up to the pass that could not finish because the store was busy.
    nonisolated func noteIngestDrainBusyFailure() {
        ingestDrainProgress.withLock { $0.busyFailure = $0.completed }
    }

    /// Only new ticks after the last busy-failed pass can re-arm an expired attempt.
    nonisolated func hasIngestDrainProgress(since mark: UInt64) -> Bool {
        ingestDrainProgress.withLock { $0.completed != mark && $0.completed > $0.busyFailure }
    }
}
