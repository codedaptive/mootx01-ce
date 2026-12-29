// macOS-only, as DaemonReadiness is: iOS is embedded-only
// (EstatePlatformCapability.embeddedOnly) and has no resident provider.
#if os(macOS)
import AriaMCPWire
import ServingLib

/// A transport that has been authenticated to a resident daemon.
///
/// A distinct type rather than a flag, because the readiness argument rests on
/// being unable to reach gate 3 without having passed gate 2. An authenticator
/// cannot express "authenticated" by returning a bare transport.
///
/// It forwards `send` unchanged. The credential rides on the wrapped transport
/// (typically an `HTTPTransport` with a `GatewayRequestAuthorization`); this
/// wrapper carries the authenticator's assertion that authentication happened,
/// not the secret or a cryptographic proof of peer identity.
public struct AuthenticatedDaemonTransport: GatewayTransport, Sendable {

    /// The authenticated wire to the daemon.
    private let transport: any GatewayTransport

    /// The daemon-issued session this transport speaks on. Non-empty by
    /// contract; readiness refuses an empty identifier.
    public let sessionIdentifier: String

    /// Wrap an authenticated transport.
    public init(transport: any GatewayTransport, sessionIdentifier: String) {
        self.transport = transport
        self.sessionIdentifier = sessionIdentifier
    }

    /// Forward one JSON-RPC frame to the authenticated transport.
    public func send(_ request: JSONRPCRequest) async throws -> JSONRPCResponse? {
        try await transport.send(request)
    }
}

#endif // os(macOS)
