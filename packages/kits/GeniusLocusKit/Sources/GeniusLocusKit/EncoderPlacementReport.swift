// EncoderPlacementReport.swift — GeniusLocusKit
//
// Where each of an estate's encoders runs, as one read: the span encoder
// (the Arctic recall and duty encoder) and the cross encoder (the MiniLM pair
// classifier behind the retrieval-time rerank stage), each for both lanes
// (`EncoderLane`: recall, bulk). The serve command prints one stderr line per
// report after encoder activation and the estate status carries the list, so
// an operator sees a model off its requested unit without reading the
// unified log.
//
// Each report names the unit its lane requested (`encoder.compute_unit` for
// the recall lane, `encoder.bulk_compute_unit` for the bulk lane, both
// `neural-engine` by default; EncoderComputeUnits.swift) and the unit it runs
// on. While the two units match, the bulk lane shares the recall lane's
// encoder and reports its placement; otherwise the bulk lane reports its own
// encoder, or `not-loaded` while none is held (built on first bulk use,
// released when the span-encode queue is empty).
//
// The unit is the load path the seam took (`ComputePlacement`), not a
// placement proof; see ComputePlacement.swift. An encoder whose runtime has no
// unit choice (a pure-Swift test double) reports `cpu`. The cross encoder is
// checked at open and loaded at its first rerank, so until then (and after an
// idle release) it reports `not-loaded` with no reason, meaning lane on, idle; a missing or
// mismatched model reports `not-loaded` with `model_unavailable` (lane off)
// and a failed load `not-loaded` with `temporarily_unavailable` (a retry is
// pending). A build that cannot load one reports no cross entry.

import Foundation
import CorpusKit

/// One encoder of an estate for one lane, the unit the lane requested, and
/// the compute unit it runs on.
public struct EncoderPlacementReport: Sendable, Equatable {

    /// Which encoder seam the report describes.
    public enum Kind: String, Sendable, Equatable {
        /// The span encoder (recall rerank and the span-encode duty).
        case span
        /// The cross encoder (the retrieval-time pair classifier).
        case cross
    }

    /// The compute unit, in the wire vocabulary.
    public enum Unit: String, Sendable, Equatable {
        /// Loaded on the Neural Engine.
        case neuralEngine = "neural-engine"
        /// Loaded on the GPU.
        case gpu
        /// Loaded on the CPU, or a runtime with no unit choice.
        case cpu
        /// Not resident: checked and idle (no reason), lane off, or a failed
        /// load awaiting its retry (the reason says which).
        case notLoaded = "not-loaded"

        /// The report unit of a compute unit.
        init(_ unit: ComputePlacement.Unit) {
            switch unit {
            case .neuralEngine: self = .neuralEngine
            case .gpu: self = .gpu
            case .cpu: self = .cpu
            }
        }
    }

    /// The encoder seam.
    public let kind: Kind
    /// The lane the report is for.
    public let lane: EncoderLane
    /// The model the seam runs (or would load).
    public let modelID: String
    /// The unit the lane's setting requested.
    public let requestedUnit: ComputePlacement.Unit
    /// Where it runs.
    public let unit: Unit
    /// Why it is off its requested unit, or why the cross encoder's lane is
    /// off or temporarily unavailable; `nil` otherwise.
    public let fallbackReason: String?

    /// A report of `kind` for `lane` running `modelID` on `unit` after
    /// requesting `requestedUnit`.
    public init(kind: Kind, lane: EncoderLane, modelID: String, requestedUnit: ComputePlacement.Unit,
                unit: Unit, fallbackReason: String? = nil) {
        self.kind = kind
        self.lane = lane
        self.modelID = modelID
        self.requestedUnit = requestedUnit
        self.unit = unit
        self.fallbackReason = fallbackReason
    }

    /// The report for an encoder whose seam reported `placement`: its unit
    /// and fallback reason, or the CPU when the seam has no unit choice
    /// (`nil`).
    init(kind: Kind, lane: EncoderLane, modelID: String, requestedUnit: ComputePlacement.Unit,
         placement: ComputePlacement?) {
        self.init(kind: kind, lane: lane, modelID: modelID, requestedUnit: requestedUnit,
                  unit: placement.map { Unit($0.unit) } ?? .cpu, fallbackReason: placement?.fallbackReason)
    }

    /// The serve-start stderr line for this report on the estate
    /// `estateUUID` (printed lower-case):
    /// `mootx01 encoder: estate <uuid> <model-id> <kind> <lane> on <unit>`,
    /// followed by ` (requested <unit>)` when the lane runs on another unit
    /// than it requested, and ` (fallback: <reason>)` when a reason is
    /// recorded. No newline.
    public func serveLine(estateUUID: UUID) -> String {
        var line = "mootx01 encoder: estate \(estateUUID.uuidString.lowercased()) \(modelID) \(kind.rawValue) \(lane.rawValue) on \(unit.rawValue)"
        if unit.rawValue != requestedUnit.rawValue { line += " (requested \(requestedUnit.rawValue))" }
        if let fallbackReason { line += " (fallback: \(fallbackReason))" }
        return line
    }
}
