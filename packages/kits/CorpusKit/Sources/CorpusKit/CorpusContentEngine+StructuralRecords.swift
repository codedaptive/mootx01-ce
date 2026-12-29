// CorpusContentEngine+StructuralRecords.swift
// Structural provider and prepared-record types, and the bounded concurrent map.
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
    /// Immutable provider snapshot for one bounded parallel embed pass.
    /// Internal so `embedQueueRecords` (CorpusContentEngine+EmbedQueueRecords.swift)
    /// and the coverage backfill (CorpusContentEngine+BackfillCoverage.swift) can build it.
    struct StructuralProvider: Sendable {
        let provider: any EmbeddingProvider
        let modelID: String
        let modelVersion: String
        let basisDigest: String
        /// True for the default slot (index 0) and for all slots in standalone
        /// mode — only these slots write the binary (Hamming) vector lane.
        let writeBinary: Bool
        /// True when the pass's desired claim set holds this slot's lane-1 key: only
        /// then does the slot write a whole-record float row.
        let writeFloat: Bool
    }

    /// Output of one bounded parallel embed worker — pure compute, no storage
    /// writes. Internal so `embedQueueRecords` (CorpusContentEngine+EmbedQueueRecords.swift)
    /// can return it and CorpusContentEngine+DrainIndexBatch.swift and
    /// CorpusContentEngine+IndexWholeContentBatch.swift can consume it.
    struct PreparedStructuralRecord: Sendable {
        let record: CorpusContentRecord
        let tokens: [String]
        let vectorRows: [VectorPayloadInput]
        let covered: [(CorpusContentID, String, String)]
    }

    func boundedConcurrentMap<Input: Sendable, Output: Sendable>(
        _ inputs: [Input], cap: Int,
        _ work: @escaping @Sendable (Input) async throws -> Output
    ) async throws -> [Output] {
        precondition(cap >= 1)
        var results = [Output?](repeating: nil, count: inputs.count)
        var start = 0
        while start < inputs.count {
            let end = min(start + cap, inputs.count)
            try await withThrowingTaskGroup(of: (Int, Output).self) { group in
                for index in start..<end {
                    let input = inputs[index]
                    group.addTask { (index, try await work(input)) }
                }
                for try await (index, output) in group { results[index] = output }
            }
            start = end
        }
        return results.map { $0! }
    }
}
