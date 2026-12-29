import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import SubstrateTypes

/// One fact-chain model and the compute unit it loaded on, as
/// `moot_estate_status` reports it under `fact_models`: `model`,
/// `requested_unit` and `unit` (`neural-engine` | `gpu` | `cpu`), and
/// `fallback_reason` (omitted when it loaded on its preferred unit).
public struct AriaV2FactModelPlacementEntry: Sendable, Equatable {
    public let model: String
    public let requestedUnit: String
    public let unit: String
    public let fallbackReason: String?

    /// An entry for `model`, loaded on `unit` after preferring `requestedUnit`.
    public init(model: String, requestedUnit: String, unit: String, fallbackReason: String? = nil) {
        self.model = model
        self.requestedUnit = requestedUnit
        self.unit = unit
        self.fallbackReason = fallbackReason
    }

    /// The wire entry for a ModelRuntimeKit placement.
    init(_ placement: ModelPlacement) {
        self.init(model: placement.model, requestedUnit: placement.requestedUnit.rawValue, unit: placement.unit.rawValue,
                  fallbackReason: placement.fallbackReason)
    }
}
