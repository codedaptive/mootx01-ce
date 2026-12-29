// GeniusLocusKit+encoderPlacements.swift — GeniusLocusKit
//
// The per-lane encoder placement read (EncoderPlacementReport.swift).

import Foundation
import CorpusKit

public extension GeniusLocusKit {

    /// Where each encoder of the estate at `handle` runs, per lane: the span
    /// encoder's recall and bulk reports when one is registered, then the
    /// cross encoder's when this build can load one (trait `CrossEncoder`) or
    /// a scorer slot is held. No span reports while the span-encoder lane is
    /// dead for this open (it holds no encoder; bulk and rerank are dropped). Empty when the estate has no
    /// encoder. Reads the registered seams only; never loads a model.
    func encoderPlacements(for handle: EstateHandle) async -> [EncoderPlacementReport] {
        var reports: [EncoderPlacementReport] = []
        let units = encoderComputeUnits
        if let encoder = spanEncoders[handle], !(encoder is DeadSpanEncoderLane) {
            let modelID = encoder.spec.modelID
            let recall = await encoder.computePlacement()
            reports.append(EncoderPlacementReport(
                kind: .span, lane: .recall, modelID: modelID, requestedUnit: units.compute, placement: recall))
            if units.sharesOneEncoder {
                reports.append(EncoderPlacementReport(
                    kind: .span, lane: .bulk, modelID: modelID, requestedUnit: units.bulk, placement: recall))
            } else if case .loaded(let bulk)? = bulkSpanEncoders[handle] {
                reports.append(EncoderPlacementReport(
                    kind: .span, lane: .bulk, modelID: modelID, requestedUnit: units.bulk,
                    placement: await bulk.computePlacement()))
            } else {
                reports.append(EncoderPlacementReport(
                    kind: .span, lane: .bulk, modelID: modelID, requestedUnit: units.bulk, unit: .notLoaded))
            }
        }
        let packaged = CrossEncoderProfile.minilmL6.modelID
        var recallCross: EncoderPlacementReport?
        switch pairScorers[handle] {
        case .resident(let scorer, _, _, _)?:
            recallCross = EncoderPlacementReport(
                kind: .cross, lane: .recall, modelID: scorer.profile.modelID, requestedUnit: units.compute,
                placement: await scorer.computePlacement())
        case .idle?, .loading?:
            // Checked and not resident: lane on, idle.
            recallCross = EncoderPlacementReport(
                kind: .cross, lane: .recall, modelID: packaged, requestedUnit: units.compute, unit: .notLoaded)
        case .off(let reason)?:
            recallCross = EncoderPlacementReport(
                kind: .cross, lane: .recall, modelID: packaged, requestedUnit: units.compute, unit: .notLoaded,
                fallbackReason: reason)
        case .retrying?:
            recallCross = EncoderPlacementReport(
                kind: .cross, lane: .recall, modelID: packaged, requestedUnit: units.compute, unit: .notLoaded,
                fallbackReason: CrossEncoderStage.Reason.temporarilyUnavailable)
        case nil:
#if MOOTX01_CROSS_ENCODER
            recallCross = EncoderPlacementReport(
                kind: .cross, lane: .recall, modelID: packaged, requestedUnit: units.compute, unit: .notLoaded)
#endif
            break
        }
        if let recallCross {
            reports.append(recallCross)
            if units.sharesOneEncoder {
                reports.append(EncoderPlacementReport(
                    kind: .cross, lane: .bulk, modelID: recallCross.modelID, requestedUnit: units.bulk,
                    unit: recallCross.unit, fallbackReason: recallCross.fallbackReason))
            } else if case .loaded(let bulk)? = bulkPairScorers[handle] {
                reports.append(EncoderPlacementReport(
                    kind: .cross, lane: .bulk, modelID: bulk.profile.modelID, requestedUnit: units.bulk,
                    placement: await bulk.computePlacement()))
            } else {
                reports.append(EncoderPlacementReport(
                    kind: .cross, lane: .bulk, modelID: recallCross.modelID, requestedUnit: units.bulk,
                    unit: .notLoaded))
            }
        }
        return reports
    }
}
