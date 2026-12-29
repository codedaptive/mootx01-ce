// ShadowGenerationLifecycleTests+GenerationCount.swift: generations stay bounded across reindex cycles.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension ShadowGenerationLifecycleTests {
    // MARK: BOUND — generation count stays bounded across successive reindex cycles

    /// Drives 12 successive full shadow-swap cycles (begin → write → publish → reclaim)
    /// against one model and asserts the governing invariant:
    ///
    ///   After a completed cycle-plus-reclaim, exactly ONE distinct generation
    ///   exists in the vectors table and the total row count equals VECTORS_PER_CYCLE.
    ///   Neither metric grows with the cycle number.
    ///
    /// Prints the per-cycle series (iteration, distinct generations, total rows).
    @Test("BOUND: generation count stays bounded across N successive reindex cycles")
    func generationCountStaysBoundedAcrossReindexCycles() async throws {
        let storage = try await openVectorStorage()
        let store = VectorStore(storage: storage)
        let modelID = "bound-measurement"
        let cycleCount = 12
        let vectorsPerCycle = 5

        // Seed the initial serving generation (generation 0).
        // Subsequent cycles will replace these rows via shadow swap.
        for i in 0..<vectorsPerCycle {
            try await writeBinaryVector(
                to: store, itemID: "item-\(i)", modelID: modelID,
                seed: UInt64(i + 1))
        }

        print("BOUND TEST — \(cycleCount) cycles, \(vectorsPerCycle) vectors/cycle")
        print("Iteration | Distinct Generations | Total Rows")

        for cycle in 1...cycleCount {
            // Open a new shadow generation.
            _ = try await store.beginShadowGeneration(modelIDs: [modelID])

            // Write the same item set into the shadow. Using the same item IDs
            // as the previous serving generation simulates a normal full reindex
            // where all items are re-embedded into the new model generation.
            for i in 0..<vectorsPerCycle {
                try await writeBinaryVector(
                    to: store, itemID: "item-\(i)", modelID: modelID,
                    seed: UInt64(cycle * 1000 + i))
            }

            // Promote the shadow to serving.
            try await store.publishShadowGeneration(modelIDs: [modelID])

            // Reclaim the old serving generation's rows.
            _ = try await store.reclaimSupersededGenerations()

            // Measure what is physically on disk after reclaim.
            let distinctGens = try await distinctGenerations(storage: storage, modelID: modelID)
            let totalRows    = try await totalVectorRowCount(storage: storage, modelID: modelID)

            print("\(cycle) | \(distinctGens.count) | \(totalRows)")

            // The bound: exactly one generation and exactly vectorsPerCycle rows
            // survive a completed swap + reclaim.
            #expect(
                distinctGens.count == 1,
                "Cycle \(cycle): expected 1 distinct generation after reclaim; got \(distinctGens.count) — \(distinctGens)"
            )
            #expect(
                totalRows == vectorsPerCycle,
                "Cycle \(cycle): expected \(vectorsPerCycle) total rows after reclaim; got \(totalRows)"
            )
        }
    }
}
