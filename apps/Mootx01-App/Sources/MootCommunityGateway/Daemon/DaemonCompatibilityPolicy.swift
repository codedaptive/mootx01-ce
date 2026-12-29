// macOS-only, as the rest of the daemon contract: iOS is embedded-only
// (EstatePlatformCapability.embeddedOnly) and has no resident provider.
#if os(macOS)
import AriaMCPWire
import Foundation

/// Judges a published descriptor against the contract this client implements.
///
/// Every gate fails closed. There is no "best effort" path and no negotiation:
/// a client that proceeds against a daemon it only partially agrees with is a
/// client that will discover the disagreement at the worst possible moment.
public struct DaemonCompatibilityPolicy: Sendable, Equatable {

    /// The provider whose descriptors this policy accepts.
    public let providerIdentifier: String

    /// The service this policy accepts.
    public let serviceIdentifier: String

    /// The descriptor schema this policy can parse.
    public let schemaVersion: Int

    /// The client/daemon contract revision this policy implements.
    public let contractRevision: Int

    /// The MCP protocol version this policy requires.
    public let mcpProtocolVersion: String

    /// The capabilities a daemon must advertise.
    public let requiredCapabilities: Set<DaemonCapability>

    /// The management revision this client implements (from `DaemonContract.managementRevision`).
    /// Used in the 4-axis vector check: the provider's `managementRevisionMinimum` must be ≤
    /// this value ≤ `managementRevisionMaximum`, or the descriptor is refused with
    /// `.vectorIncompatible(.keepOwnerNoOverlap)`.
    public let managementRevision: UInt64

    /// Build a policy. Production uses `.current`; the explicit initializer
    /// exists so a test can express "a client on the next revision" without
    /// mutating global constants.
    public init(
        providerIdentifier: String,
        serviceIdentifier: String,
        schemaVersion: Int,
        contractRevision: Int,
        mcpProtocolVersion: String,
        requiredCapabilities: Set<DaemonCapability>,
        managementRevision: UInt64 = DaemonContract.managementRevision
    ) {
        self.providerIdentifier = providerIdentifier
        self.serviceIdentifier = serviceIdentifier
        self.schemaVersion = schemaVersion
        self.contractRevision = contractRevision
        self.mcpProtocolVersion = mcpProtocolVersion
        self.requiredCapabilities = requiredCapabilities
        self.managementRevision = managementRevision
    }

    /// The policy every client in this build uses, read straight off
    /// `DaemonContract` so the constants have exactly one home.
    public static let current = DaemonCompatibilityPolicy(
        providerIdentifier: DaemonContract.providerIdentifier,
        serviceIdentifier: DaemonContract.serviceIdentifier,
        schemaVersion: DaemonContract.schemaVersion,
        contractRevision: DaemonContract.supportedContractRevision,
        mcpProtocolVersion: DaemonContract.mcpProtocolVersion,
        requiredCapabilities: DaemonContract.requiredCapabilities,
        managementRevision: DaemonContract.managementRevision
    )

    /// Whether a URL addresses a daemon on this machine.
    ///
    /// Requires all three of scheme, literal loopback host, and an explicit
    /// port. The port requirement is not pedantry: without it a descriptor
    /// could name `http://127.0.0.1` and URLSession would silently dial port
    /// 80, which is not a port this daemon ever binds.
    ///
    /// - Parameter endpoint: The endpoint from a descriptor.
    /// - Returns: `true` when the endpoint is a loopback daemon address.
    public static func isLoopbackEndpoint(_ endpoint: URL) -> Bool {
        guard endpoint.scheme?.lowercased() == DaemonContract.endpointScheme else { return false }
        // URL strips the brackets from a literal IPv6 host, so `http://[::1]:4242`
        // reports "::1" here and compares directly against the literal set.
        guard let host = endpoint.host?.lowercased(),
              DaemonContract.loopbackHosts.contains(host) else { return false }
        guard let port = endpoint.port, port > 0 else { return false }
        return true
    }
}

#endif // os(macOS)
