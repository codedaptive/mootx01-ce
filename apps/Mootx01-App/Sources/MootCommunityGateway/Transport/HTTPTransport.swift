// Kept over 150 lines: send(_:) alone is about 200 lines and reads the private
// authorize, verifyResponse and redirectPolicy stored properties, so it stays with them.
import Foundation
import AriaMCPWire
import ServingLib

// HTTPTransport and its helper types (BoundedLoopbackResponse,
// BoundedResponseReadError, LoopbackSocketOwner) are macOS-only: they implement the
// loopback-HTTP transport to a resident daemon, and iOS is embedded-only with no
// daemon to reach (EstatePlatformCapability.embeddedOnly). LoopbackSocketOwner lives
// in Daemon/LoopbackSocketOwner.swift, also guarded, so the two guards must agree.
#if os(macOS)

/// The HTTP transport to a running MOOT resident daemon (ARIA_MCP_SPEC §5).
///
/// Sends one JSON-RPC 2.0 frame as an HTTP POST body to the daemon's loopback
/// endpoint, decodes the JSON-RPC response from the HTTP body. The server
/// (HTTPServer in ARIA_MCP) speaks byte-identical JSON-RPC; the dispatcher is
/// transport-neutral and does not change when the transport changes.
///
/// Wire contract:
///   - POST to `endpoint` (127.0.0.1:<port>, default path "/")
///   - Body: compact JSON-RPC 2.0 object, Content-Type: application/json
///   - No Origin header (native MCP clients send none; the server allows absent origins)
///   - HTTP 200 → JSON-RPC response in the body (tool calls and errors both 200)
///   - HTTP 202 → notification (no `id`); returns nil per JSON-RPC 2.0 spec
///   - Non-2xx → GatewayTransportError.unexpectedHTTPStatus
///   - Connection refused or unreachable → GatewayTransportError.connectionRefused
///   - Request timeout → GatewayTransportError.timeout
///   - Malformed JSON or missing JSON-RPC fields → GatewayTransportError.malformedResponse
///
/// Security: loopback-only (CE). The daemon binds 127.0.0.1 and enforces a
/// DNS-rebinding guard on the server side (absent/loopback Origin allowed, any
/// other Origin rejected 403). This client sends no Origin, which is the correct
/// native-client posture. This type does not handle tokens: any token handling
/// composes above it.
///
/// Bonjour advertisement and LAN/Local Network entitlement (NSBonjourServices,
/// NSLocalNetworkUsageDescription) are not part of this transport. This type is
/// loopback-only: it connects to 127.0.0.1 and does not discover or contact
/// remote hosts. LAN discovery is not implemented in the Community edition.
public struct HTTPTransport: GatewayTransport, Sendable {

    /// The largest authenticated response admitted into memory. This matches
    /// the daemon's request ceiling and bounds both fixed-length and streamed
    /// replies before the response MAC verifier receives them.
    static let authenticatedResponseMaxBodyBytes = 4 * 1024 * 1024

    /// The loopback endpoint of the resident daemon (e.g. `http://127.0.0.1:4242`).
    public let endpoint: URL

    /// Request timeout. The daemon is local — 30 s covers any plausible tool call
    /// including expensive search and dreaming operations.
    public let timeout: TimeInterval

    /// The optional per-request authorization seam. `nil` — the default, and
    /// what every existing caller gets — sends the request exactly as built,
    /// with no credential of any kind. Loopback CE has no authentication to
    /// perform, so an unauthorized transport is the correct posture there.
    private let authorize: GatewayRequestAuthorization?

    /// Verifies the raw response before it is parsed. `nil` — the default —
    /// leaves the unauthenticated path exactly as it was.
    private let verifyResponse: GatewayResponseVerification?

    /// Redirect behaviour. `.follow` is the default; the first-party lane passes
    /// `.refuse`.
    private let redirectPolicy: GatewayRedirectPolicy

    /// Build a transport to a loopback daemon endpoint.
    ///
    /// Every parameter after `endpoint` is defaulted. The unauthenticated path
    /// passes none of them and sends each request exactly as built.
    ///
    /// - Parameters:
    ///   - endpoint: The daemon's loopback endpoint.
    ///   - timeout: Request timeout. 30 s covers any plausible local tool call.
    ///   - authorize: Stamps a credential onto each outbound request. Omit it
    ///     (the default) for the unauthenticated path; the request is then sent
    ///     byte-for-byte as built.
    ///   - verifyResponse: Verifies the raw status, content type, and body
    ///     before any parsing. Omit for the unauthenticated path.
    ///   - redirectPolicy: `.refuse` on an endpoint-pinned lane.
    public init(
        endpoint: URL,
        timeout: TimeInterval = 30.0,
        authorize: GatewayRequestAuthorization? = nil,
        verifyResponse: GatewayResponseVerification? = nil,
        redirectPolicy: GatewayRedirectPolicy = .follow
    ) {
        self.endpoint = endpoint
        self.timeout = timeout
        self.authorize = authorize
        self.verifyResponse = verifyResponse
        self.redirectPolicy = redirectPolicy
    }

    /// POST one JSON-RPC 2.0 frame to the daemon and return the decoded response.
    ///
    /// Returns `nil` for HTTP 202 (the server's notification path: the request
    /// carried no `id`, so the JSON-RPC spec forbids a reply and the server sends
    /// an empty 202). All other outcomes either return a `JSONRPCResponse` or
    /// throw a named `GatewayTransportError`.
    public func send(_ request: JSONRPCRequest) async throws -> JSONRPCResponse? {
        // Build the JSON-RPC request body. JSONValue.encoded() matches the server's
        // serializer exactly (same Foundation JSONSerialization path), so the bytes
        // are round-trip identical to what StdioServer and HTTPServer produce.
        let requestValue = buildRequestValue(request)
        let body: Data
        do {
            body = try requestValue.encoded()
        } catch {
            throw GatewayTransportError.malformedResponse("Failed to encode outbound JSON-RPC request: \(error)")
        }

        // Held for the response-id check below. A notification carries no id and
        // gets no reply, so that guard is only reached when one was sent.
        let requestID = request.id

        var urlRequest = URLRequest(url: endpoint, timeoutInterval: timeout)
        urlRequest.httpMethod = "POST"
        urlRequest.httpBody = body
        // Content-Type: application/json — the server requires this for POST routing.
        urlRequest.setValue("application/json", forHTTPHeaderField: "Content-Type")
        // No Origin header: native MCP clients (Claude Code, Claude Desktop, this app)
        // do not set Origin. The server's CSRF guard allows absent Origins. Sending a
        // synthetic Origin would require it to be loopback or the server would 403.

        // Authorization, when a client supplied one. Fail closed: a request the
        // client could not authorize is never sent bare, because a daemon that
        // happens to accept it would have been reached without proof of who was
        // asking — the exact condition the authenticated-first-party capability
        // exists to prevent.
        if let authorize {
            let authorized: URLRequest
            do {
                authorized = try await authorize(urlRequest)
            } catch {
                // The raw error is deliberately NOT interpolated. An authorizer
                // fails while holding a credential, and its error description is
                // the likeliest place for that credential — or a token fragment,
                // or a Keychain item path — to end up. This value reaches UI and
                // logs, so it carries only a bounded, opaque code.
                throw GatewayTransportError.authorizationFailed(
                    endpoint: endpoint,
                    code: Self.authorizationCode(for: error)
                )
            }
            // Header-only seam, enforced rather than documented.
            if authorized.url != urlRequest.url {
                throw GatewayTransportError.authorizationAlteredRequest(endpoint: endpoint, field: "url")
            }
            if authorized.httpMethod != urlRequest.httpMethod {
                throw GatewayTransportError.authorizationAlteredRequest(endpoint: endpoint, field: "httpMethod")
            }
            if authorized.httpBody != urlRequest.httpBody {
                throw GatewayTransportError.authorizationAlteredRequest(endpoint: endpoint, field: "httpBody")
            }
            // A streamed body would bypass the httpBody comparison entirely, so
            // it is refused outright rather than trusted.
            if authorized.httpBodyStream != nil {
                throw GatewayTransportError.authorizationAlteredRequest(endpoint: endpoint, field: "httpBodyStream")
            }
            urlRequest = authorized
        }

        let data: Data
        let status: Int
        let contentType: String
        let responseHeaders: [String: String]
        do {
            if verifyResponse != nil || redirectPolicy == .refuse {
                // URLSession drains paced redirect bodies before any callback
                // can reject the response. The pinned lane therefore performs
                // one raw loopback exchange: judge the head first, then admit a
                // bounded body under one absolute deadline.
                let bounded = try await Self.boundedAuthenticatedResponse(
                    for: urlRequest, timeout: timeout
                )
                data = bounded.body
                status = bounded.status
                contentType = bounded.contentType
                responseHeaders = bounded.headers
            } else {
                // The unauthenticated path: the shared session, which
                // follows redirects. Only the authenticated first-party lane
                // needs the stricter bounded reader.
                let (received, response) = try await URLSession.shared.data(for: urlRequest)
                guard let httpResponse = response as? HTTPURLResponse else {
                    throw BoundedResponseReadError.malformed
                }
                data = received
                status = httpResponse.statusCode
                contentType = httpResponse.value(forHTTPHeaderField: "Content-Type") ?? ""
                responseHeaders = httpResponse.allHeaderFields.reduce(into: [:]) { result, field in
                    guard let name = field.key as? String, let value = field.value as? String else { return }
                    result[name.lowercased()] = value
                }
            }
        } catch BoundedResponseReadError.redirect(let status) {
            throw GatewayTransportError.redirectRefused(endpoint: endpoint, status: status)
        } catch BoundedResponseReadError.unexpectedStatus(let status) {
            throw GatewayTransportError.unexpectedHTTPStatus(endpoint: endpoint, status: status)
        } catch BoundedResponseReadError.tooLarge {
            throw GatewayTransportError.responseTooLarge(
                endpoint: endpoint, limit: Self.authenticatedResponseMaxBodyBytes
            )
        } catch BoundedResponseReadError.timeout {
            throw GatewayTransportError.timeout(endpoint: endpoint, after: timeout)
        } catch BoundedResponseReadError.malformed,
                BoundedResponseReadError.wrongMediaType {
            throw GatewayTransportError.malformedResponse(
                "Invalid authenticated HTTP response from loopback endpoint \(endpoint)"
            )
        } catch BoundedResponseReadError.connection {
            throw GatewayTransportError.connectionRefused(endpoint: endpoint)
        } catch let urlError as URLError {
            switch urlError.code {
            case .cannotConnectToHost, .networkConnectionLost,
                 .notConnectedToInternet:
                throw GatewayTransportError.connectionRefused(endpoint: endpoint)
            case .timedOut:
                throw GatewayTransportError.timeout(endpoint: endpoint, after: timeout)
            default:
                throw GatewayTransportError.connectionRefused(endpoint: endpoint)
            }
        } catch {
            // Any other transport-level failure (DNS, TLS, etc.) maps to connection refused
            // because this is a loopback endpoint — the only expected failure is the daemon
            // not running. TLS is not used on loopback CE.
            throw GatewayTransportError.connectionRefused(endpoint: endpoint)
        }

        // AUTHENTICATED LANE: verify the raw response before ANYTHING
        // interprets it — before the status is branched on and long before the
        // body reaches a parser. The verifier is handed exactly what the
        // response MAC covers: the status, the content type as sent, and the
        // body bytes as received.
        if let verifyResponse {
            do {
                try await verifyResponse(urlRequest, status, contentType, responseHeaders, data)
            } catch {
                // Same redaction discipline as the authorization seam: a
                // verifier fails while holding session material, so only a
                // bounded opaque code crosses this boundary.
                throw GatewayTransportError.responseVerificationFailed(
                    endpoint: endpoint, code: Self.authorizationCode(for: error)
                )
            }
        }

        // HTTP 204: the authenticated lane's notification acknowledgement. The
        // body is empty by definition and has already been MAC-verified above,
        // so there is nothing to parse and no reply to return.
        if status == 204 {
            return nil
        }

        // HTTP 202: notification path. The request had no `id`; the server sent an
        // empty 202 Accepted body. Return nil per JSON-RPC 2.0 (no reply for notifications).
        if status == 202 {
            return nil
        }

        guard (200..<300).contains(status) else {
            throw GatewayTransportError.unexpectedHTTPStatus(
                endpoint: endpoint,
                status: status
            )
        }

        // Parse the response body as a JSON-RPC frame using the server's own
        // decoding path (JSONValue.parse → JSONRPCResponse.decode).
        let parsed: JSONValue
        do {
            parsed = try JSONValue.parse(data)
        } catch {
            throw GatewayTransportError.malformedResponse(
                "Response body from \(endpoint) is not valid JSON: \(error)"
            )
        }

        guard let rpcResponse = JSONRPCResponse.decode(parsed) else {
            throw GatewayTransportError.malformedResponse(
                "Response body from \(endpoint) is not a valid JSON-RPC 2.0 response"
            )
        }

        // Bind the answer to the question. A response carrying a different id
        // — or none — is not an answer to this request, and accepting it would
        // let a confused or hostile peer pair any result with any call.
        guard rpcResponse.id == requestID else {
            throw GatewayTransportError.responseIdentifierMismatch(endpoint: endpoint)
        }

        return rpcResponse
    }

    /// A bounded, opaque token naming only the KIND of authorization failure.
    ///
    /// Derived from the error's type name, never its description: a type name
    /// cannot contain a credential, and capping the length keeps a pathological
    /// generic type from turning a log line into a payload.
    private static func authorizationCode(for error: any Error) -> String {
        let typeName = String(describing: type(of: error))
        let allowed = typeName.filter { $0.isLetter || $0.isNumber || $0 == "_" || $0 == "." }
        guard !allowed.isEmpty else { return "unknown" }
        return String(allowed.prefix(64))
    }

    /// Build the JSON-RPC 2.0 request as a JSONValue so `encoded()` serializes it
    /// with the same path the server uses for responses — keeping round-trip
    /// byte-identity between the two JSON-RPC directions.
    private func buildRequestValue(_ request: JSONRPCRequest) -> JSONValue {
        var obj: [String: JSONValue] = [
            "jsonrpc": .string(request.jsonrpc),
            "method":  .string(request.method),
        ]
        if let id = request.id {
            obj["id"] = id
        }
        if let params = request.params {
            obj["params"] = params
        }
        return .object(obj)
    }
}

/// Decode a JSON-RPC 2.0 response from the server's serialized JSONValue format.
///
/// The server serializes responses as
/// `{"jsonrpc":"2.0","id":<id>,"result":<v>}` or
/// `{"jsonrpc":"2.0","id":<id>,"error":{"code":<n>,"message":<s>}}`.
/// This mirrors `JSONRPCRequest.decode` — the same structural guard that the
/// server uses on inbound requests, applied to inbound responses on the client.
private extension JSONRPCResponse {
    static func decode(_ value: JSONValue) -> JSONRPCResponse? {
        guard let object = value.objectValue else { return nil }
        guard let jsonrpc = object["jsonrpc"]?.stringValue, jsonrpc == "2.0" else { return nil }
        guard let id = object["id"] else { return nil }
        if let result = object["result"] {
            return .ok(id, result)
        }
        if let errObj = object["error"]?.objectValue,
           let code = errObj["code"]?.intValue,
           let message = errObj["message"]?.stringValue {
            return .failure(id, JSONRPCError(code: Int(code), message: message, data: errObj["data"]))
        }
        return nil
    }
}

private extension JSONValue {
    /// Convenience: integer value from .integer case (Int64 → Int).
    var intValue: Int64? {
        if case .integer(let n) = self { return n }
        return nil
    }
}

#endif // os(macOS)
