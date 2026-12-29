import Testing
import ServingLib

package struct DispatchJSONRPCRow: Sendable, CustomTestStringConvertible {
    package enum Expected: Sendable {
        case exact(JSONRPCResponse?)
        case failurePrefix(code: Int, prefix: String)
    }

    package let name: String
    package let body: String
    package let expected: Expected
    package let handled: Int

    package var testDescription: String { name }
}
