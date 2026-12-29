import Foundation

/// The MCP `initialize` request the bridge sends to a backend at startup so the
/// first real tools/call is not rejected for a missing handshake. The id is 0 on
/// the backend's own (disjoint) id space — the bridge never forwards a client id to
/// a backend during startup.
func backendInitializeMessage() throws -> Data {
    let initMsg = JSONValue.object([
        "jsonrpc": .string("2.0"), "id": .number(0),
        "method": .string("initialize"),
        "params": .object([
            "protocolVersion": .string("2024-11-05"),
            "capabilities": .object([:]),
            "clientInfo": .object([
                "name": .string("moot-bridge"),
                "version": .string("0.1.0"),
            ]),
        ]),
    ])
    return try JSONEncoder().encode(initMsg)
}
