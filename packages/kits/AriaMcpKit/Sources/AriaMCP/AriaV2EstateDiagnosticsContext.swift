import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import SubstrateTypes

/// The context that binds every v2 estate diagnostic to one caller, session,
/// clock, and selected estate.  The service does not borrow mutable dispatcher
/// state and never treats a caller-supplied estate as an authorization grant.
public struct AriaV2EstateDiagnosticsContext: Sendable {
    public let estateID: UUID
    public let estateName: String
    public let callerID: String
    public let serverIdentity: String
    public let sessionID: String
    public let buildSerial: String
    /// Version-skew advisory injected at server construction time.  `nil` when
    /// the host detected no mismatch between the installed plugin and this binary.
    /// Surfaced verbatim under the `version_skew` key in the structured data of
    /// `moot_estate_ping` and `moot_estate_status`; omitted entirely when `nil`.
    public let versionSkewAdvisory: String?
    /// Upstream-release advisory provider.  Evaluated ONLY inside the `ping`
    /// and `status` provider methods — both are `async`, so `await` is safe
    /// there.  `nil` when the host wired no provider (stdio one-shots, the
    /// aria-mcp dev server).  The host owns the network boundary and caches
    /// the feed on a TTL; calling it only from orientation calls keeps the
    /// probe frequency bounded rather than per tool call.
    public let updateAdvisoryProvider: (@Sendable () async -> String?)?
    public let now: @Sendable () -> Date
    public let accessGate: any AriaV2EstateDiagnosticsAccessGate

    public init(
        estateID: UUID,
        estateName: String,
        callerID: String,
        serverIdentity: String,
        sessionID: String,
        buildSerial: String,
        versionSkewAdvisory: String? = nil,
        updateAdvisoryProvider: (@Sendable () async -> String?)? = nil,
        now: @escaping @Sendable () -> Date = { Date() },
        accessGate: any AriaV2EstateDiagnosticsAccessGate = AriaV2AllowEstateDiagnosticsAccess()
    ) {
        self.estateID = estateID
        self.estateName = estateName
        self.callerID = callerID
        self.serverIdentity = serverIdentity
        self.sessionID = sessionID
        self.buildSerial = buildSerial
        self.versionSkewAdvisory = versionSkewAdvisory
        self.updateAdvisoryProvider = updateAdvisoryProvider
        self.now = now
        self.accessGate = accessGate
    }
}
