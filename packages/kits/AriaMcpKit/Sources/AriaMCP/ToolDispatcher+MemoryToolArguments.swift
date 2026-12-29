import AriaMCPWire
import Foundation
import MootProductIdentity
import LocusKit
import GeniusLocusKit
import SubstrateTypes
import OSLog
import ServingLib

extension ToolDispatcher {
    // MARK: - Argument helpers

    /// The path guard on the path argument `key`. Check 1 is the shared
    /// decoder pair (absent: missing; present but not a string, null
    /// included: must be a string); checks 2-5 carry the shared -32602 data
    /// with no correction.
    func validateMemPath(_ args: [String: JSONValue], key: String = "path") throws -> String {
        guard let value = args[key] else {
            throw AriaV2InvalidArgument.missingRequired(key).jsonRPCError
        }
        guard case .string(let path) = value else {
            throw AriaV2InvalidArgument.invalidScalar(key, expected: "string").jsonRPCError
        }
        func refuse(_ message: String) -> JSONRPCError {
            AriaV2InvalidArgument(path: key, message: message).jsonRPCError
        }
        let lower = path.lowercased()
        if MemoryToolText.contains(lower, "%2e") || MemoryToolText.contains(lower, "%2f") {
            throw refuse("URL-encoded traversal in path: \(path)")
        }
        if MemoryToolText.contains(path, "..") {
            throw refuse("Path traversal detected: \(path)")
        }
        // The root is a whole path segment: "/memories2/x" and "/memoriesx" are outside it.
        guard MemoryToolText.same(path, memoriesRoot) || MemoryToolText.hasPrefix(path, memoriesRoot + "/") else {
            throw refuse("Path must start with \(memoriesRoot): \(path)")
        }
        // A non-empty segment that begins with "." is hidden ("/memories/.git/x", "/memories/./x").
        if MemoryToolText.pathSegments(path).contains(where: { $0.utf8.first == 0x2E }) {
            throw refuse("Hidden path components not allowed: \(path)")
        }
        return path
    }

    /// The string argument `key`: nil when absent, the string when it is one,
    /// and the shared wrong-type -32602 object for any other value, null included.
    func memStringArgument(_ args: [String: JSONValue], _ key: String) throws -> String? {
        guard let value = args[key] else { return nil }
        guard case .string(let string) = value else {
            throw AriaV2InvalidArgument.invalidScalar(key, expected: "string").jsonRPCError
        }
        return string
    }

    /// The integer argument `key`: nil when absent, the value when it is a JSON
    /// integer or a double that is exactly an `Int64` (a whole double such as
    /// `2.0`), and the shared wrong-type -32602 object for any other
    /// value (a string, a number with a fraction, an out-of-range double, null).
    func memIntegerArgument(_ args: [String: JSONValue], _ key: String) throws -> Int64? {
        guard let value = args[key] else { return nil }
        switch value {
        case .integer, .double:
            guard let integer = value.integerValue else {
                throw AriaV2InvalidArgument.invalidScalar(key, expected: "integer").jsonRPCError
            }
            return integer
        default:
            throw AriaV2InvalidArgument.invalidScalar(key, expected: "integer").jsonRPCError
        }
    }
}
