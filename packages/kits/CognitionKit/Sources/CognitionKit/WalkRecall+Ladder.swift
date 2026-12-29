import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

extension WalkRecall {
    /// Runs the ladder with its estate reads taken from `reads`; the public
    /// entry passes the GeniusLocusKit actor as both `reads` and `kit`. Stage 1
    /// runs `shaped` (its session_hybrid path hands `kit` to the shaped
    /// recipe's hybrid recall hook); Stage 2 runs PreciseRecall on `reads`.
    /// Parameters, result and errors otherwise as the public entry.
    static func run(
        reads: some RecipeEstateReads,
        kit: GeniusLocusKit,
        shaped: ShapedRecall = ShapedRecall(),
        handle: EstateHandle,
        query: String,
        filter: LocusKit.Filter,
        limit: Int,
        now: Date
    ) async throws -> WalkRecallOutcome {

        // MARK: Stage 1 — ShapedRecall with session_hybrid preset.
        //
        // Run ShapedRecall for PreciseMatch-shaped results with content. The
        // pool is at least stage1Pool, even when `limit` is smaller.
        let shapedOut = try await shaped.run(
            input: .init(query: query, preset: stage1Preset, filter: filter,
                         limit: max(limit, stage1Pool), now: now),
            estate: handle, reads: reads, kit: kit)

        let stage1Matches = shapedOut.matches.map { m in
            WalkMatch(id: m.id, room: m.room, content: m.content,
                      score: m.score, stage: .stage1SessionHybrid, spanHit: m.spanHit)
        }

        // Dispatch the Stage 1 result through TierAscendingQueryProtocol.computeLocal
        // (B-1). Every local-scope query takes this path, so the protocol
        // structure is observed even when no peer tier is contacted.
        //
        // The dispatch closure is synchronous, so the async ShapedRecall result
        // is fetched above and returned through it. computeLocal passes
        // primitiveName and primitiveInput to the closure, which ignores them.
        //
        // targetTier .peer is intercepted by computeLocal, so no budget is consumed.
        let taqRows: [RecallScore] = shapedOut.matches.compactMap { m in
            guard let uuid = UUID(uuidString: m.id) else { return nil }
            return RecallScore(rowId: uuid, score: Float32(m.score))
        }
        let prebuiltResult = RecallResult(rows: taqRows, primitiveName: stage1Preset)
        let taq = TierAscendingQuery(
            originatingEstate: handle.estateUUID,
            primitiveName: "walk_recall_stage1",
            primitiveInput: Data(),
            targetTier: .peer,
            privacyBudget: DPParameters(),
            queryHLC: HLC.zero)
        // computeLocal returns prebuiltResult unchanged, and the value is discarded:
        // stage1Matches carry the content.
        let _ = TierAscendingQueryProtocol.computeLocal(
            query: taq,
            dispatch: { _, _ in prebuiltResult })

        // MARK: Stop criterion — topGap ≥ stopThreshold (0.25).
        //
        // Relative gap between rank-1 and rank-2 scores, computed as in
        // RecallDiscrimination.classify's HIGH_MARGIN arm:
        //   topGap = (s0 - s1) / max(|s0|, eps)
        let stage1Scores = stage1Matches.map { $0.score }
        if isConfident(stage1Scores) {
            return WalkRecallOutcome(
                matches: Array(stage1Matches.prefix(limit)),
                stage: .stage1SessionHybrid,
                stoppedEarly: true)
        }

        // MARK: Stage 2 — PreciseRecall with "hamming+text" composition.
        //
        // Runs only when Stage 1 is not confident. Uses stage2Composition.
        let stage2Precise = try await PreciseRecall.run(
            reads: reads,
            handle: handle,
            query: query,
            filter: filter,
            limit: limit,
            pool: PreciseRecall.defaultPool,
            composition: stage2Composition,
            now: now)

        let stage2Matches = stage2Precise.map { m in
            WalkMatch(id: m.id, room: m.room, content: m.content,
                      score: m.score, stage: .stage2PreciseHamming, spanHit: m.spanHit)
        }

        return WalkRecallOutcome(
            matches: stage2Matches,
            stage: .stage2PreciseHamming,
            stoppedEarly: false)
    }
}
