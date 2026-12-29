import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import SubstrateTypes

/// One encoder of the estate for one lane and the compute unit it runs on,
/// as `moot_estate_status` reports it under `encoders`: `kind` (`span` |
/// `cross`), `lane` (`recall` | `bulk`), `model_id`, `requested_unit`
/// (`neural-engine` | `gpu` | `cpu`: the lane's `encoder` setting), `unit`
/// (`neural-engine` | `gpu` | `cpu` | `not-loaded`) and `fallback_reason`
/// (omitted when there is none).
public struct AriaV2EncoderPlacementEntry: Sendable, Equatable {
    public let kind: String
    public let lane: String
    public let modelID: String
    public let requestedUnit: String
    public let unit: String
    public let fallbackReason: String?

    /// An entry for `kind` serving `lane`, running `modelID` on `unit` after
    /// requesting `requestedUnit`, with the reason it is off its requested
    /// unit or not loaded when one is recorded.
    public init(kind: String, lane: String, modelID: String, requestedUnit: String, unit: String,
                fallbackReason: String? = nil) {
        self.kind = kind
        self.lane = lane
        self.modelID = modelID
        self.requestedUnit = requestedUnit
        self.unit = unit
        self.fallbackReason = fallbackReason
    }

    /// The wire entry for a GeniusLocusKit placement report.
    init(_ report: EncoderPlacementReport) {
        self.init(kind: report.kind.rawValue, lane: report.lane.rawValue, modelID: report.modelID,
                  requestedUnit: report.requestedUnit.rawValue, unit: report.unit.rawValue,
                  fallbackReason: report.fallbackReason)
    }
}
