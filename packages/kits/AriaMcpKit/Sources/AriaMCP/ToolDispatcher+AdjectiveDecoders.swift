import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib

extension ToolDispatcher {
    func decodeSensitivity(_ value: JSONValue?) throws -> AdjectiveSensitivity {
        guard let name = try optionalString(value, argument: "sensitivity") else { return .normal }
        switch name {
        case "normal": return .normal
        case "elevated": return .elevated
        case "restricted": return .restricted
        case "secret": return .secret
        default:
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "Unknown sensitivity: \(name)"
            )
        }
    }

    /// Decode the optional `exportability` arg for a capture or update call.
    ///
    /// Absent → `.private_` (privacy-preserving default; callers that omit it
    /// produce private drawers).
    /// Accepted string values mirror the `AdjectiveExportability` case names:
    /// `"private"` → `.private_`, `"public"` → `.public_`.
    func decodeExportability(_ value: JSONValue?) throws -> AdjectiveExportability {
        guard let name = try optionalString(value, argument: "exportability") else { return .private_ }
        switch name {
        case "private": return .private_
        case "public": return .public_
        default:
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "Unknown exportability: \(name). Accepted values: private, public"
            )
        }
    }

    /// Decode the optional `classificationScheme` arg for a capture.
    /// Absent defaults to `.udc`.
    func decodeClassificationScheme(_ value: JSONValue?) throws -> ClassificationScheme {
        guard let name = try optionalString(value, argument: "classificationScheme") else { return .udc }
        guard let scheme = ClassificationScheme(rawValue: name) else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "Unknown classification scheme: \(name)"
            )
        }
        return scheme
    }

    func decodeContentKind(_ value: JSONValue?) throws -> ContentKind {
        guard let name = try optionalString(value, argument: "kind") else { return .prose }
        switch name {
        case "prose": return .prose
        case "code": return .code
        case "transcript": return .transcript
        case "list": return .list
        case "structuredJSON": return .structuredJSON
        case "imageCaption": return .imageCaption
        default:
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "Unknown content kind: \(name)"
            )
        }
    }
}
