import Foundation

/// Stamps a per-request authorization onto an outbound HTTP frame.
///
/// The resident daemon authenticates first-party clients
/// (`DaemonCapability.authenticatedFirstParty`). How it does so — a session
/// header, a per-request signature — is the daemon provider's business, not the
/// transport's, so the transport takes a closure and asks it to return the
/// request it should actually send.
///
/// It is `async` because a real credential is not sitting in memory: it comes
/// from the Keychain, or from a session that may need refreshing, and both are
/// awaits. It is `throws` because a client that cannot authorize a request must
/// fail the request rather than send it bare.
///
/// The closure receives the fully-built request (URL, method, body, and
/// Content-Type already set) and returns the request to send. Returning the
/// input unchanged is a valid no-op.
///
/// It may add or change HEADERS ONLY. The destination, the HTTP method, and the
/// body are fixed by the caller, and `HTTPTransport` re-checks all three after
/// the closure returns. An authorizer able to rewrite them could redirect an
/// estate call to another host or silently swap its payload — a
/// credential-shaped hook is not a request-rewriting hook.
public typealias GatewayRequestAuthorization = @Sendable (URLRequest) async throws -> URLRequest
