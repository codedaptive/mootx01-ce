import Foundation
import ServingLib

package enum GatewayJSONText {
    package static func pretty(_ value: JSONValue) -> String {
        do {
            return try render(value.foundationObject)
        } catch {
            return "(unrenderable JSON: \(error))"
        }
    }

    package static func pretty(_ response: JSONRPCResponse) -> String {
        do {
            return try render(JSONSerialization.jsonObject(with: response.encoded(), options: .fragmentsAllowed))
        } catch {
            return "(unrenderable JSON: \(error))"
        }
    }

    private static func render(_ object: Any) throws -> String {
        let data = try JSONSerialization.data(
            withJSONObject: object,
            options: [.fragmentsAllowed, .prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
        )
        return String(decoding: data, as: UTF8.self)
    }
}
