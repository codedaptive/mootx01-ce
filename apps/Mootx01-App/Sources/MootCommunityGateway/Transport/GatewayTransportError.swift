import Foundation

/// Transport-level errors for `HTTPTransport`. Each case names the real condition
/// (connection refused, timeout, non-2xx, malformed response) so callers can react
/// to the specific failure mode without inspecting raw error strings.
public enum GatewayTransportError: Error, CustomStringConvertible {

    /// The daemon is not running or the port is wrong. Loopback-only: if the
    /// process is local, ECONNREFUSED means the daemon is not listening.
    case connectionRefused(endpoint: URL)

    /// The request timed out waiting for the daemon to respond. `after` is the
    /// configured `URLRequest.timeoutInterval`.
    case timeout(endpoint: URL, after: TimeInterval)

    /// The server responded with an HTTP status code outside 2xx. The status
    /// is included so the caller can distinguish 403 (CSRF guard fired, wrong
    /// Origin) from 503 (gate shed the connection) from 4xx/5xx tool routing
    /// errors. JSON-RPC-level failures (method errors, invalid params) always
    /// return HTTP 200 with a JSON-RPC error payload — they never reach here.
    case unexpectedHTTPStatus(endpoint: URL, status: Int)

    /// The response body could not be decoded as a valid JSON-RPC 2.0 frame.
    /// Includes a diagnostic reason string naming which structural check failed.
    case malformedResponse(_ reason: String)

    /// The client could not authorize the request, so it was never sent. Only
    /// reachable when a `GatewayRequestAuthorization` was supplied; the
    /// unauthenticated loopback path cannot produce this case.
    ///
    /// `code` is a bounded, opaque token naming the kind of failure. It never
    /// carries the authorizer's own error text, which is where a credential
    /// would leak into UI and logs.
    case authorizationFailed(endpoint: URL, code: String)

    /// The authorization seam returned a request differing from the one this
    /// transport built, in a field it may not touch. `field` names the first
    /// violation found. The request is never sent.
    case authorizationAlteredRequest(endpoint: URL, field: String)

    /// The daemon answered with a JSON-RPC id that is not the one sent. The
    /// response is discarded: an unpaired result cannot be attributed to any
    /// request this client made.
    case responseIdentifierMismatch(endpoint: URL)

    /// The response failed authentication — a bad or missing response MAC, or a
    /// mismatched status, content type, sequence, or body. The body was never
    /// parsed. `code` is bounded and opaque for the same reason as
    /// `authorizationFailed`: the verifier fails while holding session material.
    case responseVerificationFailed(endpoint: URL, code: String)

    /// An authenticated peer declared or streamed a response beyond the hard
    /// in-memory ceiling. It is discarded before MAC verification or parsing.
    case responseTooLarge(endpoint: URL, limit: Int)

    /// The daemon answered an endpoint-pinned request with a redirect. Never
    /// followed: the whole premise of the first-party lane is one exact
    /// endpoint, and a followed redirect leaves it.
    case redirectRefused(endpoint: URL, status: Int)

    public var description: String {
        switch self {
        case .connectionRefused(let endpoint):
            return "Cannot connect to resident daemon at \(endpoint) — is mootx01 running on that port?"
        case .timeout(let endpoint, let after):
            return "Request to resident daemon at \(endpoint) timed out after \(after) s"
        case .unexpectedHTTPStatus(let endpoint, let status):
            return "Resident daemon at \(endpoint) returned HTTP \(status) (expected 200 or 202)"
        case .malformedResponse(let reason):
            return "Malformed JSON-RPC response from resident daemon: \(reason)"
        case .authorizationFailed(let endpoint, let code):
            return "Cannot authorize a request to resident daemon at \(endpoint) (\(code))"
        case .authorizationAlteredRequest(let endpoint, let field):
            return "Authorization altered the \(field) of a request to resident daemon at "
                + "\(endpoint); the seam may add headers only"
        case .responseIdentifierMismatch(let endpoint):
            return "Resident daemon at \(endpoint) answered with a JSON-RPC id that does not "
                + "match the request"
        case .responseVerificationFailed(let endpoint, let code):
            return "Cannot authenticate the response from resident daemon at \(endpoint) (\(code)); "
                + "the body was not parsed"
        case .responseTooLarge(let endpoint, let limit):
            return "Resident daemon at \(endpoint) exceeded the authenticated response limit "
                + "of \(limit) bytes"
        case .redirectRefused(let endpoint, let status):
            return "Resident daemon at \(endpoint) answered with HTTP \(status); redirects are "
                + "never followed on the authenticated first-party lane"
        }
    }
}
