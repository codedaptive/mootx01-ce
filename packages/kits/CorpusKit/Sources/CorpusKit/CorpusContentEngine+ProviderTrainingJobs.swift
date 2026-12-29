// CorpusContentEngine+ProviderTrainingJobs.swift
// Training constants, the per-provider training job types and the fan-out width.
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
    // MARK: - Training

    /// Minimum content-count threshold for a "stable" auto-trained basis.
    ///
    /// Below this count a 2× corpus growth triggers a growth retrain;
    /// above it only explicit `reindex(now:)` retrains (the "stable" contract).
    /// Produces at most log₂(50) ≈ 6 implicit retrains before the basis is
    /// stable — exponential doubling, stopping at the threshold.
    ///
    /// The constant is public so tests can assert on it without magic numbers.
    public static let perDocAutoRetrainStableChunkThreshold = 50

    /// Training page size: how many canonical records stream through the
    /// accumulators per page. Bounds transient text memory to one page;
    /// accumulator state is vocabulary-scale regardless of page size, and
    /// the trained basis is byte-identical for every page size.
    public static let trainingPageSize = 2_000

    /// One provider's immutable input to the bounded training fan-out.
    struct ProviderTrainingJob: Sendable {
        let slotIndex: Int
        let modelID: String
        let modelVersion: String
        let freshBasisBlob: Data
        let witness: any TrainableEmbeddingBasis
    }

    /// One provider's fully-computed, not-yet-durable generation. The worker
    /// writes no durable state; the actor publishes these in slot order.
    struct PreparedProviderTraining: Sendable {
        let job: ProviderTrainingJob
        let provider: any EmbeddingProvider & Sendable
        let countsAccumulator: any TrainableEmbeddingBasis
        let basisRow: PersistedBasis
        let countsRow: PersistedCounts
        let basisDigest: String
        let subsumedReferences: [PersistedCountsReference]
        /// Content IDs that listed in activeContentIDs() but resolved nil from
        /// the source during corpus preparation. Each becomes a non-subsumed
        /// sentinel reference row inside the publication transaction.
        let skippedIDs: [CorpusContentID]
    }

    /// Conservative memory admission for concurrent provider training. The
    /// calibrated per-worker envelope mirrors the migration capacity gate:
    /// 2 GiB fixed plus 320 KiB per active content row. The default budget is
    /// 80% of physical RAM; operators may lower it explicitly. At least one
    /// worker is always admitted, so a low budget still makes progress.
    static func providerTrainingParallelism(
        contentCount: Int,
        providerCount: Int,
        environment: [String: String] = ProcessInfo.processInfo.environment,
        physicalMemory: UInt64 = ProcessInfo.processInfo.physicalMemory,
        processorCount: Int = ProcessInfo.processInfo.activeProcessorCount
    ) -> Int {
        guard providerCount > 0 else { return 1 }
        let explicit = environment["MOOT_PROVIDER_TRAINING_MEMORY_BUDGET_BYTES"]
            .flatMap(UInt64.init)
            ?? environment["MOOT_MIGRATION_MEMORY_BUDGET_BYTES"].flatMap(UInt64.init)
        let budget = explicit ?? physicalMemory * 4 / 5
        let perWorker = 2 * UInt64(1_024 * 1_024 * 1_024)
            + UInt64(max(0, contentCount)) * UInt64(320 * 1_024)
        let memoryWorkers = max(1, Int(budget / max(1, perWorker)))
        return max(1, min(providerCount, max(1, processorCount), memoryWorkers))
    }
}
