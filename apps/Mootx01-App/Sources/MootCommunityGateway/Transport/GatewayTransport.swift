import Foundation
import AriaMCPWire
import ServingLib

// MARK: - GatewayTransport  (transport seam)
//
// Every adapter in this app drives the dispatcher in-process. A real LAN
// surface (Siri reaching the MOOT over the network, Claude Desktop via
// mcp-remote) needs a transport between the client and the dispatcher. The
// seam:
//   - GatewayTransport: the one-send protocol both transports conform to.
//   - InProcessTransport (Sources/MootGateway/Engine, a separate target): the embedded path (no wire, direct dispatcher call).
//   - HTTPTransport: the real loopback-HTTP transport to a running resident daemon
//     (ARIA_MCP_SPEC §5): URLSession POST of a JSON-RPC 2.0 frame to the daemon's
//     127.0.0.1 endpoint, decode the JSON-RPC response from the body.
//
// The server half (HTTPServer in ARIA_MCP) and this client half speak
// byte-identical JSON-RPC frames — only the framing differs (HTTP body vs
// newline-delimited stdio). The wire contract is:
//   - POST to the configured loopback endpoint (default path "/")
//   - Body: JSON-RPC 2.0 object {"jsonrpc":"2.0","id":<id>,"method":<m>,"params":<p>}
//   - Content-Type: application/json
//   - No Origin header (native MCP clients send none; the server allows absent origins)
//   - Response: HTTP 200 with a JSON-RPC response body for tool calls;
//               HTTP 202 with empty body for notifications (no id → no reply)
//   - Error responses (non-2xx) name the transport condition, not a JSON-RPC one

/// A transport carries one JSON-RPC request to a dispatcher and returns the
/// response. The dispatcher is identical across transports (ARIA_MCP_SPEC §5:
/// "only JSON-RPC crosses the wire … the handlers do not change with the
/// transport").
public protocol GatewayTransport: Sendable {
    func send(_ request: JSONRPCRequest) async throws -> JSONRPCResponse?
}
