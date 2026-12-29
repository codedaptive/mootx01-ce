// DatasetTools+ArgumentHelpers.swift
// Required-string and sensitivity argument decoding.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import ServingLib

extension DatasetTools {

    // MARK: - Argument helpers

    static func requireString(
        _ args: [String: JSONValue], _ key: String
    ) throws -> String {
        guard let val = args[key]?.stringValue, !val.isEmpty else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "Missing required string argument: \(key)")
        }
        return val
    }

    static func decodeSensitivity(
        _ value: JSONValue?
    ) throws -> AdjectiveSensitivity {
        guard let str = value?.stringValue else { return .normal }
        switch str.lowercased() {
        case "normal": return .normal
        case "elevated": return .elevated
        case "restricted": return .restricted
        case "secret": return .secret
        default:
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "sensitivity must be normal, elevated, restricted, or secret; " +
                "got '\(str)'")
        }
    }
}
