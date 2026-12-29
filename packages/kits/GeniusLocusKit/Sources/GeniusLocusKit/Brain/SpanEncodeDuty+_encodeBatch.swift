import Foundation
import CorpusKit
import LocusKit
import SubstrateKernel
import SynapseKit

extension SpanEncodeDuty {

    static func _encodeBatch(
        context: some SpanEncodeEstateContext,
        encoder: (any SpanEncoder)?,
        writer: some SpanVectorWriter,
        limit: Int,
        gate: ForegroundGate? = nil,
        now: Date
    ) async throws -> SpanEncodeBatchResult {
        guard let encoder else {
            GLKLog.kit.warning("spanEncode: encoder is nil — duty skipped, all bits stay clear")
            return SpanEncodeBatchResult(encoded: 0, skipped: 0, failed: 0)
        }

        let pending = try await context.pendingSpanEncodeBatch(limit: limit)
        guard !pending.isEmpty else {
            return SpanEncodeBatchResult(encoded: 0, skipped: 0, failed: 0)
        }

        let spec = encoder.spec
        await encoder.reattemptEngine()

        let planned = planSpanBatch(pending, spec: spec)
        let staged = await stageSpanWrites(
            planned.plans, allTexts: planned.allTexts, encoder: encoder, spec: spec, maxSpans: limit, gate: gate)

        try await writer.beginBatch()
        let writes = await writeSpanWrites(staged.staged, context: context, writer: writer, gate: gate)
        var failed = staged.failed + writes.failed
        var encodedSourceIDs: [String] = []
        for (item, spans) in writes.written {
            do {
                try await context.setSpanIndexed(drawerID: item.id, indexed: true, now: now)
                encodedSourceIDs.append(item.id)
                GLKLog.kit.debug("spanEncode: encoded drawer=\(item.id, privacy: .public) spans=\(spans, privacy: .public)")
            } catch {
                failed += 1
                GLKLog.kit.warning("spanEncode: drawer=\(item.id, privacy: .public) error: \(error, privacy: .public)")
            }
        }

        try await writer.endBatch()

        return SpanEncodeBatchResult(
            encoded: encodedSourceIDs.count, skipped: planned.skipped + writes.skipped, failed: failed,
            encodedSourceIDs: encodedSourceIDs, firstFailure: staged.firstFailure, gaveWay: staged.gaveWay || writes.gaveWay)
    }
}
