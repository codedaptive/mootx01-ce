// HTTPServer+Route.swift

import AriaMCPWire
import Foundation
import LoopbackHTTP
import ServingLib

extension HTTPServer {
    /// Route one HTTP request to an HTTP response carrying a JSON-RPC frame.
    ///
    /// MCP Streamable HTTP: the JSON-RPC request arrives as the POST body. The
    /// parse → decode → dispatch → encode path is identical to
    /// `StdioServer.handleFrame`, so the JSON-RPC bytes match across transports.
    /// JSON-RPC-level failures return HTTP 200 with a JSON-RPC error object (the
    /// error lives in the body, per JSON-RPC-over-HTTP convention); a
    /// notification (no id) gets HTTP 202 with no body.
    ///
    /// NOTE: `GET /api/events` (SSE event stream) is NOT routed here. It is
    /// handled earlier in `serve()` before `route()` is called, because SSE
    /// requires holding the socket open past the lifetime of a single
    /// request/response pair (the SSE loop writes to the fd until the client
    /// disconnects or the keep-alive heartbeat fails). `route()` only handles
    /// stateless request→response exchanges.
    static func route(
        _ request: HTTPRequest,
        dispatcher: ARIA_MCPDispatcher,
        topologyReader: (@Sendable (String?) async -> Data?)? = nil,
        estateHosts: [EstateHostStatus] = []
    ) async -> HTTPResponse {
        await routeServingRequest(
            request,
            profile: .mootx01,
            handler: dispatcher,
            hostRoutes: AriaHostRoutes(dispatcher: dispatcher, topologyReader: topologyReader, estateHosts: estateHosts),
            logger: Logging.stderr
        )
    }
}
