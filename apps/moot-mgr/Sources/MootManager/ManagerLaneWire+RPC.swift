// ManagerLaneWire+RPC.swift
//
// The manager lane's JSON-RPC call framing: one method POSTed to /mcp with the
// session token (MOOTX01_CLI_INTERFACE §5.6). Its reply is read by `rpcReply`
// (ManagerLaneWire+RPCReply.swift).

import Foundation

extension ManagerLaneWire {
    private struct RPCBody: Encodable {
        enum Key: String, CodingKey { case jsonrpc, id, method, params }
        let method: String
        let params: (any Encodable & Sendable)?

        func encode(to encoder: any Encoder) throws {
            var container = encoder.container(keyedBy: Key.self)
            try container.encode("2.0", forKey: .jsonrpc)
            try container.encode(1, forKey: .id)
            try container.encode(method, forKey: .method)
            if let params { try container.encode(params, forKey: .params) }
        }
    }

    /// One JSON-RPC request: `params` is sent only when non-nil, and the reply
    /// may be up to `ManagerLaneReplyCap.callLimit`.
    static func rpcRequest(port: UInt16, token: String, method: String, params: (any Encodable & Sendable)?) -> ManagerLaneHTTPRequest {
        var built = request(port: port, path: "/mcp", token: token, body: RPCBody(method: method, params: params))
        built.replyLimit = ManagerLaneReplyCap.callLimit
        return built
    }
}
