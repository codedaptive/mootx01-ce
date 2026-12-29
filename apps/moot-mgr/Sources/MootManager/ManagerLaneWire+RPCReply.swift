// ManagerLaneWire+RPCReply.swift
//
// The manager lane's JSON-RPC reply reading: a `/mcp` reply read as a result,
// a JSON-RPC error, or a refusal (MOOTX01_CLI_INTERFACE §5.6).

import Foundation

extension ManagerLaneWire {
    /// A 200 JSON-RPC object with `result` is that result's JSON text; one with an
    /// `error` object holding an integer `code` is `.rpcError` (its message is
    /// dropped). 403 `not_in_scope` is `.notInScope`; any other non-200 maps as
    /// `refusal(_:)` (a 202 with no error reply is `.badResponse`). Any other 200
    /// is `.badResponse`.
    static func rpcReply(_ response: ManagerLaneHTTPResponse) -> Result<Data, ManagerLaneCallError> {
        guard response.status == 200 else {
            let refused = refusal(response)
            return .failure(refused == .refused(status: 403, code: "not_in_scope") ? .notInScope : .lane(refused))
        }
        guard let object = try? JSONSerialization.jsonObject(with: response.body) as? [String: Any] else {
            return .failure(.lane(.badResponse))
        }
        if let result = object["result"], let data = try? JSONSerialization.data(withJSONObject: result, options: .fragmentsAllowed) {
            return .success(data)
        }
        if let error = object["error"] as? [String: Any], let code = error["code"] as? Int {
            return .failure(.rpcError(code: code))
        }
        return .failure(.lane(.badResponse))
    }
}
