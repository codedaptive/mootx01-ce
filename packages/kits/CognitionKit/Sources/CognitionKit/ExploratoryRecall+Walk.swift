import Foundation
import GeniusLocusKit
import LocusKit
import SubstrateML
import SubstrateTypes

extension ExploratoryRecall {
    /// Gate capabilities and explore the tunnel graph of a wing through the supplied reads.
    func run(
        input: Input,
        estate: EstateHandle,
        reads: some RecipeEstateReads
    ) async throws -> Output {
        // B-5: verify capability before any estate touch.
        try verifyCapabilities(required: requiredCapabilities)

        // Sanitise walk parameters before the walk. Unvalidated values cause:
        //   • steps ≤ 0: zero-length walk, so the visit map is empty
        //     steps above maxWalkSteps: O(steps) CPU set by the caller (DoS)
        //   • restartProbability ≥ 1.0: the walk always teleports and never progresses
        //     restartProbability < 0.0: undefined PRNG behaviour in the engine
        //   • k < 0: prefix(k) panics in some contexts
        //
        // Clamp rather than throw. The clamp bounds are constants that callers cannot exceed.
        let safeSteps = max(1, min(input.steps, Self.maxWalkSteps))
        let safeRestart = max(Float32(0.0), min(input.restartProbability, Float32(0.999)))
        let safeK = max(0, input.k)

        // 1. Read the tunnel graph via GLK (I-2).
        let tunnels = try await reads.recallTunnels(estate, wing: input.wing, includingRestricted: false)

        // 2. Parse the seed id as a UUID. An invalid id means no walk is possible.
        guard let seedRowId = UUID(uuidString: input.seedDrawerID) else {
            return Output(results: [], visitedCount: 0)
        }

        // 3. Build the adjacency from drawer-to-drawer tunnels whose source and target
        // parse as UUIDs. The walk samples neighbours uniformly; edges are unweighted.
        var adjacency: [RowId: [RowId]] = [:]
        for tunnel in tunnels {
            guard
                let srcStr = tunnel.sourceDrawerId,
                let tgtStr = tunnel.targetDrawerId,
                let srcUUID = UUID(uuidString: srcStr),
                let tgtUUID = UUID(uuidString: tgtStr)
            else { continue }
            adjacency[srcUUID, default: []].append(tgtUUID)
        }

        // 4. Seed absent from the graph: no walk.
        guard adjacency[seedRowId] != nil else {
            return Output(results: [], visitedCount: 0)
        }

        // 5. Derive the RNG seed from the seed id with FNV hash64. No wall clock (B-6).
        let rngSeed = FNV.hash64(input.seedDrawerID)

        // 6. Run the walk. The engine owns all math (B-1, I-1).
        let visits = RandomWalks.walkWithRestart(
            seed: seedRowId,
            steps: safeSteps,
            restartProbability: safeRestart,
            rngSeed: rngSeed,
            adjacency: adjacency)

        // 7. Rank by visit count, excluding the seed. The caller already knows the
        // seed, and listing it would dilute the results.
        let visitedCount = visits.count
        var ranked: [ExploratoryResult] = visits.compactMap { (rowId, count) in
            guard rowId != seedRowId else { return nil }
            return ExploratoryResult(drawerID: rowId.uuidString, visitCount: count)
        }
        // Ties break on drawerID ascending, so the order is deterministic.
        ranked.sort {
            if $0.visitCount != $1.visitCount { return $0.visitCount > $1.visitCount }
            return $0.drawerID < $1.drawerID
        }
        if safeK > 0 {
            ranked = Array(ranked.prefix(safeK))
        }

        return Output(results: ranked, visitedCount: visitedCount)
    }
}
