// macOS-only: SecCode and ServiceManagement APIs are absent from the iOS SDK. iOS is
// embedded-only (EstatePlatformCapability.embeddedOnly) and has no resident provider,
// so it must not compile daemon-contract code. The whole file is guarded.
#if os(macOS)
import AriaMCPWire
import Foundation
import MootProductIdentity
import ServingLib

// MARK: - Resident daemon contract
//
// Both macOS applications are clients of ONE resident, daemon-owned estate.
// Neither macOS GUI creates or opens SQLite; iOS and iPadOS keep their
// embedded estate. Before a client may speak to a daemon it must agree with
// that daemon on a contract. `DaemonContract`, `DaemonCapability`,
// `DaemonDescriptor`, `DaemonDescriptorDefect`, `DaemonCompatibility` and
// `DaemonCompatibilityPolicy` are the whole of that agreement:
//
//   - who published the daemon (provider) and which service it is,
//   - which revision of the client/daemon contract it implements,
//   - which MCP protocol version its dispatcher negotiates,
//   - where it listens (loopback only, never a route off this machine),
//   - what it can do (capabilities).
//
// Two properties of this contract are load-bearing.
//
// First, it is EDITION-NEUTRAL. The descriptor names identifiers and a
// revision, not a product tier. Community, Pro, and Enterprise clients
// evaluate the identical contract against the identical daemon, so a daemon
// never has to know which application is asking before it can be judged
// compatible.
//
// Second, it carries NO ESTATE PATH AND NO ESTATE KEY. A descriptor is a
// routing and compatibility record. The moment a descriptor could hand a
// client a file path or a SQLCipher key, "the GUI never owns SQLite" would
// stop being a structural guarantee and become a convention. The daemon owns
// the estate; a client is told how to *ask*, never how to *open*.
//
// Nothing in this contract authorizes anything. Compatibility is necessary and
// never sufficient — `DaemonReadiness` requires an authenticated session and a
// completed MCP handshake on top of a compatible descriptor before a caller
// exists at all.

/// The fixed identifiers and versions a client requires of a resident daemon.
///
/// These are constants rather than configuration on purpose: a client that can
/// be pointed at an arbitrary provider over an arbitrary endpoint is a client
/// that can be pointed at an impostor.
public enum DaemonContract {

    /// The installer-owned provider that arbitrates the resident daemon. This
    /// is the `com.mootx01.mgr` LaunchAgent label the installer registers
    /// (`MootInstallerCore.Paths.launchAgentLabel`) — the one component
    /// permitted to publish a descriptor a client will act on.
    public static let providerIdentifier = MootProductIdentity.Services.managerLabel

    /// The resident daemon service itself: the `com.mootx01.daemon` LaunchAgent
    /// label (`MootInstallerCore.Paths.daemonLabel`) that owns the estate and
    /// serves the ARIA tool surface.
    public static let serviceIdentifier = MootProductIdentity.Services.daemonLabel

    /// The `serverInfo.name` the daemon's dispatcher reports at `initialize`.
    /// The resident daemon runs the `aria-mcp` dispatcher, which advertises
    /// "ARIA_MCP" (see `AriaMCPMain`). A handshake that reports any other name
    /// is not the daemon this client contracted with.
    public static let serverName = "ARIA_MCP"

    /// The descriptor wire-schema this client can parse. Bumped only when the
    /// descriptor's own field set changes, independently of `contractRevision`.
    /// Records of any other schema are refused rather than upgraded: an older
    /// record may carry no MAC, so there is nothing to verify it with.
    ///
    /// The companion `ProviderVersionVector` travels ALONGSIDE the descriptor,
    /// not embedded in it, so `DaemonDescriptor` keeps its field set. A
    /// schema-3 descriptor's MAC covers both `descriptor.macInput()`
    /// (length-prefixed) and the 7 vector scalar fields; `verifySchema3MAC`
    /// must be used instead of `canonical.verifyMAC` for any schema-3 descriptor.
    public static let schemaVersion = 3

    /// The management revision this client implements. Compared against the
    /// provider's `managementRevisionMinimum`/`managementRevisionMaximum` range
    /// during the 4-axis compatibility check.
    ///
    /// Bumped when the management protocol between the app and the provider
    /// changes in a way that is not backward-compatible with older provider builds.
    public static let managementRevision: UInt64 = 1

    /// The client/daemon contract revision this client implements. A daemon on
    /// a different revision is refused rather than negotiated down: a partially
    /// understood contract is the failure mode this whole file exists to
    /// prevent.
    public static let supportedContractRevision = 2

    /// The authentication scheme this client speaks. Never negotiated: security
    /// properties do not downgrade, so a descriptor naming any other scheme is
    /// refused outright rather than falling back to an unauthenticated path.
    public static let authProtocol = "hmac-sha256-hkdf-v1"

    /// Which root credential the descriptor must be authenticated under.
    public static let authKeyIdentifier = "installation-root-v1"

    /// The one endpoint the first-party lane will dial, compared in full.
    ///
    /// Whole-string comparison rather than component checks: a descriptor that
    /// satisfies scheme, host, and port individually can still carry a query,
    /// a fragment, userinfo, or a different path, and each of those is a way to
    /// reach something other than the contracted endpoint.
    public static let firstPartyEndpoint = "http://127.0.0.1:4242/mcp/first-party"

    /// The daemon binary versions this client will speak to: `[1.0.0, 2.0.0)`.
    ///
    /// Inclusive lower bound, exclusive upper. Below it the daemon is too old
    /// and the user is asked to update the daemon; at or above it the daemon is
    /// newer than this client understands and the user is asked to update the
    /// app. The client never stops, downgrades, or works around a daemon
    /// outside this range.
    public static let minimumDaemonVersion = SemanticVersion(major: 1, minor: 0, patch: 0)

    /// Exclusive upper bound of the supported daemon range.
    public static let maximumDaemonVersionExclusive = SemanticVersion(major: 2, minor: 0, patch: 0)

    public static let mcpProtocolVersion = FirstPartyAuthProtocol.mcpProtocolVersion

    /// The capabilities a daemon must advertise before a client will proceed.
    ///
    /// Only authenticated first-party access is gated. It is the one capability
    /// whose absence would let a client reach an estate without proving who it
    /// is. The remaining capabilities are advertised by the daemon and recorded
    /// on the descriptor, but nothing routes through them yet, so gating on them
    /// would assert a requirement the code does not impose.
    public static let requiredCapabilities: Set<DaemonCapability> = [.authenticatedFirstParty]

    /// The literal loopback addresses a daemon endpoint may use.
    ///
    /// Literal addresses only — "localhost" is NOT accepted. A hostname is
    /// resolved through `/etc/hosts` and the resolver, so "localhost" is a name
    /// an attacker with write access to either can repoint at another machine.
    /// A literal 127.0.0.1 or ::1 cannot be repointed, which is exactly the
    /// property "the daemon is on this machine" needs.
    public static let loopbackHosts: Set<String> = ["127.0.0.1", "::1"]

    /// The only endpoint scheme a client will dial. Loopback traffic never
    /// leaves the host, so there is no TLS to terminate; an `https` endpoint
    /// would imply a remote peer, which this contract forbids outright.
    public static let endpointScheme = "http"
}
#endif // os(macOS)
