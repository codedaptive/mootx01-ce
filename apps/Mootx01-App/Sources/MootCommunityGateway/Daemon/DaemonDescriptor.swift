// macOS-only, as the rest of the daemon contract: iOS is embedded-only
// (EstatePlatformCapability.embeddedOnly) and has no resident provider.
#if os(macOS)
import Foundation

// MARK: - Descriptor

/// What a resident daemon publishes about itself.
///
/// A descriptor is a claim, not a credential. Every field here is attacker-
/// controlled input until `DaemonCompatibilityPolicy` has judged it and
/// `DaemonReadiness` has completed an authenticated handshake against it.
///
/// The fields are `var` because a client legitimately rewrites a descriptor
/// while testing and while re-reading a republished record; they are not `var`
/// to invite mutation of a descriptor already judged compatible.
public struct DaemonDescriptor: Sendable, Equatable, Codable {

    /// Wire-schema of this record. Compared against
    /// `DaemonContract.schemaVersion` before any other field is trusted.
    public var schemaVersion: Int

    /// The provider that published this descriptor.
    public var providerIdentifier: String

    /// The daemon service this descriptor describes.
    public var serviceIdentifier: String

    /// Identifies this particular running daemon process. Lets a client notice
    /// that the daemon it is talking to is not the one it handshook with.
    public var instanceIdentifier: UUID

    /// Identifies the estate the daemon owns. An identifier only — never a
    /// path, never a key. A client uses it to confirm continuity, not to open
    /// anything.
    public var estateIdentifier: UUID

    /// The daemon binary's marketing version, echoed back as `serverInfo.version`
    /// at `initialize` so a client can detect a descriptor that describes a
    /// different build than the one answering.
    public var binaryVersion: String

    /// The client/daemon contract revision the daemon implements.
    public var contractRevision: Int

    /// The MCP protocol version the daemon expects to negotiate.
    public var mcpProtocolVersion: String

    /// Where the daemon listens. Loopback only — see `DaemonContract.loopbackHosts`.
    public var endpoint: URL

    /// What the daemon advertises it can do.
    public var capabilities: Set<DaemonCapability>

    /// The authentication scheme the daemon implements.
    public var authProtocol: String

    /// Which root credential authenticated this descriptor.
    public var authKeyIdentifier: String

    /// Publication time, seconds since the Unix epoch.
    ///
    /// **Authenticated but deliberately not judged.** `publishedAt` is covered
    /// by `descriptorMAC`, so it cannot be forged or altered — but this client
    /// does not compare it against its own clock, and no gate rejects a
    /// descriptor for being old or future-dated.
    ///
    /// That is a decision, not an omission. The publisher and the reader share
    /// no trusted time source: a wall-clock comparison would reject a genuine
    /// descriptor whenever the two disagreed, and would still accept a replayed
    /// one from an attacker who simply waited. Freshness is enforced instead by
    /// `credentialGeneration` and `descriptorGeneration`, which are monotonic
    /// counters the daemon controls and `DaemonReadiness` tracks a high-water
    /// for — a comparison that needs no clock and cannot be waited out.
    ///
    /// The field is carried and MACed so it can serve diagnostics or an explicit
    /// staleness policy later without a schema change.
    public var publishedAt: UInt64

    /// Monotonic; bumped by an explicit root rotation.
    public var credentialGeneration: UInt64

    /// Monotonic; bumped whenever the descriptor is republished, so a stale
    /// record cannot be replayed as current.
    public var descriptorGeneration: UInt64

    /// The MAC over the canonical descriptor bytes. A descriptor is a claim
    /// until this verifies under a key derived from the installation root.
    public var descriptorMAC: [UInt8]

    /// Create a descriptor. Callers are normally decoders reading a published
    /// record; the memberwise form is spelled out so the field list is a
    /// documented public surface rather than a synthesized accident.
    ///
    /// The authentication fields carry no defaults on purpose: a missing one must
    /// be a compile-time break at every construction site, never a silent zero
    /// that would make an unauthenticated descriptor look complete.
    public init(
        schemaVersion: Int,
        providerIdentifier: String,
        serviceIdentifier: String,
        instanceIdentifier: UUID,
        estateIdentifier: UUID,
        binaryVersion: String,
        contractRevision: Int,
        mcpProtocolVersion: String,
        endpoint: URL,
        capabilities: Set<DaemonCapability>,
        authProtocol: String,
        authKeyIdentifier: String,
        publishedAt: UInt64,
        credentialGeneration: UInt64,
        descriptorGeneration: UInt64,
        descriptorMAC: [UInt8]
    ) {
        self.schemaVersion = schemaVersion
        self.providerIdentifier = providerIdentifier
        self.serviceIdentifier = serviceIdentifier
        self.instanceIdentifier = instanceIdentifier
        self.estateIdentifier = estateIdentifier
        self.binaryVersion = binaryVersion
        self.contractRevision = contractRevision
        self.mcpProtocolVersion = mcpProtocolVersion
        self.endpoint = endpoint
        self.capabilities = capabilities
        self.authProtocol = authProtocol
        self.authKeyIdentifier = authKeyIdentifier
        self.publishedAt = publishedAt
        self.credentialGeneration = credentialGeneration
        self.descriptorGeneration = descriptorGeneration
        self.descriptorMAC = descriptorMAC
    }
}

#endif // os(macOS)
