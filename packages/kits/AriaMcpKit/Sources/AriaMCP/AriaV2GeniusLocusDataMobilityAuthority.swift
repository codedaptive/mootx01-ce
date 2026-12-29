import AriaMCPWire
import Foundation
import EideticLib
import GeniusLocusKit
import LatticeLib
import LocusKit
import PersistenceKit
import VaultKit

/// Source-faithful direct adapter for the public GLK and VaultKit mobility
/// seams. The adapter projects their typed reports into v2 data without
/// constructing or reparsing a legacy ToolResult.
public struct AriaV2GeniusLocusDataMobilityAuthority: AriaV2DataMobilityAuthority {
    public let kit: GeniusLocusKit
    public let handle: EstateHandle
    public let selectedEstateID: UUID
    public let now: Date
    /// Caller-admitted adjective ceiling. Reclassification never reports or
    /// rewrites a drawer above this tier.
    public let maximumSensitivity: AdjectiveSensitivity
    /// Server identity threaded from the dispatcher; stamped in the audit trail
    /// of every `reanchorAnchor` write so automated FDC repairs are attributed
    /// to the MCP server, not to the estate owner.
    public let serverIdentity: String
    /// The id of the live grant behind `maximumSensitivity`, written into
    /// each read-under-grant audit row and its failure line; `nil` when no
    /// grant is live or the caller has no id for it.
    public let grantID: UUID?
    /// Whether a live grant lifts `maximumSensitivity`. Only then is a
    /// restricted or secret drawer a read takes audited before it is served.
    public let grantLive: Bool

    public init(
        kit: GeniusLocusKit, handle: EstateHandle, selectedEstateID: UUID,
        now: Date, serverIdentity: String,
        maximumSensitivity: AdjectiveSensitivity = .elevated,
        grantID: UUID? = nil, grantLive: Bool = false
    ) {
        self.kit = kit
        self.handle = handle
        self.selectedEstateID = selectedEstateID
        self.now = now
        self.serverIdentity = serverIdentity
        self.maximumSensitivity = maximumSensitivity
        self.grantID = grantID
        self.grantLive = grantLive
    }
}
