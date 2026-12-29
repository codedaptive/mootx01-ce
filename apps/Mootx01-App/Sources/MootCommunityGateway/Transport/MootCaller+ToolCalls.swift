import AriaMCPWire
import ServingLib
import Foundation

extension MootCaller {

    /// Convenience for the common `tools/call` path: name + arguments object.
    /// Returns the full GatewayCall (request + response JSON + text + isError).
    ///
    /// - Parameters:
    ///   - name: The `moot_*` tool name.
    ///   - arguments: The tool's arguments object.
    /// - Returns: The rendered call record.
    public func callToolFull(_ name: String, arguments: [String: JSONValue]) async -> GatewayCall {
        await call(method: "tools/call", params: Self.toolCallParams(name: name, arguments: arguments))
    }

    /// The raw `tools/list` result (the `moot_*` tool descriptors the daemon
    /// projects). Never throws — a read that paints UI degrades to an empty
    /// list rather than taking the surface down with the daemon.
    ///
    /// - Returns: The `tools/list` result, or `{"tools": []}` when the daemon
    ///   is unreachable or answered with an error.
    public func toolsList() async -> JSONValue {
        let empty: JSONValue = .object(["tools": .array([])])
        guard let response = try? await exchange(method: "tools/list", params: nil),
              case .result(let value) = response.payload else {
            return empty
        }
        return value
    }

    /// The `tools/call` params object. Built only by `callToolFull`; the
    /// `MootToolCalling` conformance reaches it through `callToolFull`, so every
    /// tool invocation builds the same frame.
    private static func toolCallParams(name: String, arguments: [String: JSONValue]) -> JSONValue {
        .object([
            "name": .string(name),
            "arguments": .object(arguments),
        ])
    }
}
