import CorpusKit
import SynapseKit

extension SpanEncodeDuty {

    typealias SpanStagingResult = (
        staged: [StagedSpanWrite], failed: Int, firstFailure: SpanEncodeFailureKind?, gaveWay: Bool)

    static func stageSpanWrites(
        _ plans: [SpanBatchPlan],
        allTexts: [String],
        encoder: any SpanEncoder,
        spec: EncoderModelSpec,
        maxSpans: Int,
        gate: ForegroundGate?
    ) async -> SpanStagingResult {
        var staging = SpanStaging(spec: spec)
        for group in spanEncodeGroups(plans.map(\.range), maxSpans: maxSpans) {
            if gate?.isBusy == true {
                staging.gaveWay = true
                break
            }
            let groupPlans = plans[group]
            let offset = plans[group.lowerBound].range.lowerBound
            let texts = Array(allTexts[offset..<plans[group.upperBound - 1].range.upperBound])
            let vectors: [[Float]]?
            do {
                vectors = try await encodeSpanBatch(texts, encoder: encoder)
            } catch {
                break
            }
            if let vectors {
                for plan in groupPlans {
                    staging.stage(plan, vectors: Array(vectors[(plan.range.lowerBound - offset)..<(plan.range.upperBound - offset)]))
                }
            } else if !(await stageEachDrawer(groupPlans, allTexts: allTexts, encoder: encoder, gate: gate, into: &staging)) {
                break
            }
        }
        if staging.gaveWay {
            GLKLog.kit.warning("spanEncode: \(plans.count - staging.staged.count - staging.failed, privacy: .public) owed, gave way")
        }
        return (staging.staged, staging.failed, staging.firstFailure, staging.gaveWay)
    }

    private static func stageEachDrawer(
        _ plans: ArraySlice<SpanBatchPlan>,
        allTexts: [String],
        encoder: any SpanEncoder,
        gate: ForegroundGate?,
        into staging: inout SpanStaging
    ) async -> Bool {
        for (position, plan) in plans.enumerated() {
            if position > 0, gate?.isBusy == true {
                staging.gaveWay = true
                return false
            }
            do {
                staging.stage(plan, vectors: try await encoder.encodeSpans(Array(allTexts[plan.range])))
            } catch {
                staging.fail(plan.item, kind: SpanEncodeFailureKind(error: error), reason: "\(error)")
                if SpanEncoderLaneFault.isLaneFatal(error) { return false }
            }
        }
        return true
    }
}

private struct SpanStaging {
    let spec: EncoderModelSpec
    var staged: [SpanEncodeDuty.StagedSpanWrite] = []
    var failed = 0
    var firstFailure: SpanEncodeFailureKind?
    var gaveWay = false

    mutating func stage(_ plan: SpanEncodeDuty.SpanBatchPlan, vectors: [[Float]]) {
        guard vectors.count == plan.bounds.count else {
            fail(plan.item, kind: .wrongVectorCount,
                 reason: "encoder returned \(vectors.count) vectors for \(plan.bounds.count) spans")
            return
        }
        let inputs = SpanEncodeDuty.spanInputs(content: plan.item.content, bounds: plan.bounds, vectors: vectors)
        staged.append((plan.item, SpanVectorWrite(itemID: plan.item.id, modelID: spec.modelID,
                                                  modelVersion: spec.modelVersion, spans: inputs)))
    }

    mutating func fail(_ item: SpanDrawerItem, kind: SpanEncodeFailureKind?, reason: String) {
        if failed == 0 { firstFailure = kind }
        failed += 1
        GLKLog.kit.warning("spanEncode: drawer=\(item.id, privacy: .public) error: \(reason, privacy: .public)")
    }
}
