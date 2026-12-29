import ServingLib
import Foundation

package enum GatewayResultFlattener {
    package static func flatten(
        _ response: JSONRPCResponse
    ) -> (String, JSONValue?, Bool) {
        switch response.payload {
        case .error(let error):
            return ("JSON-RPC error \(error.code): \(error.message)", nil, true)
        case .result(let value):
            guard let object = value.objectValue else {
                return (GatewayJSONText.pretty(value), nil, false)
            }
            let isError = object["isError"]?.boolValue ?? false
            let structured = object["structuredContent"]
            guard let content = object["content"]?.arrayValue else {
                return (GatewayJSONText.pretty(value), structured, isError)
            }
            let text = content.compactMap { block in
                block.objectValue?["text"]?.stringValue
            }.joined(separator: "\n")
            return (text.isEmpty ? GatewayJSONText.pretty(value) : text, structured, isError)
        }
    }
}
