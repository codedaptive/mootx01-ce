import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import SubstrateTypes

public struct AriaV2EstatePingData: Sendable, Equatable {
    public let estateID: UUID
    public let estateName: String
    public let state: String
    public let buildSerial: String
    /// Version-skew advisory forwarded from the context.  `nil` when no skew
    /// was detected.  Surfaced as `version_skew` in the structured data.
    /// Defaults to `nil` so call sites that have no advisory need not change.
    public let versionSkewAdvisory: String?
    /// Upstream-release advisory resolved from the provider at call time.
    /// `nil` when the provider is absent or returns nil (up-to-date / feed
    /// unreachable).  Surfaced as `update_available` in the structured data;
    /// omitted entirely when `nil`.  Defaults to `nil` so call sites that do
    /// not supply the provider need not change.
    public let updateAdvisory: String?
    /// Loud declaration that the estate has reached the LSA retrain document
    /// backstop (`GeniusLocusKit.lsaRetrainingDocumentBackstop`): its dense
    /// basis no longer retrains and recall is degraded until the estate is
    /// looked at. Surfaced as `lsa_retraining_degraded`; omitted when the
    /// estate is under the backstop.
    public let lsaRetrainingDegraded: String?
    public init(estateID: UUID, estateName: String, state: String, buildSerial: String,
                versionSkewAdvisory: String? = nil, updateAdvisory: String? = nil,
                lsaRetrainingDegraded: String? = nil) {
        self.estateID = estateID
        self.estateName = estateName
        self.state = state
        self.buildSerial = buildSerial
        self.versionSkewAdvisory = versionSkewAdvisory
        self.updateAdvisory = updateAdvisory
        self.lsaRetrainingDegraded = lsaRetrainingDegraded
    }
}
