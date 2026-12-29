import Foundation
import AriaMCPWire
import ServingLib

/// Typed scalar and UUID accessors over the decoded arguments. Every error
/// they raise is rooted at `parentPath`.
extension AriaV2ArgumentDecoder {
    public func requireString(_ key: String) throws -> String {
        let value = try requiredValue(for: key)
        guard let string = value.stringValue else {
            throw invalidScalar(key, expected: "string")
        }
        return string
    }

    public func optionalString(_ key: String) throws -> String? {
        guard let value = arguments[key] else { return nil }
        guard let string = value.stringValue else {
            throw invalidScalar(key, expected: "string")
        }
        return string
    }

    public func requireBoolean(_ key: String) throws -> Bool {
        let value = try requiredValue(for: key)
        guard let boolean = value.boolValue else {
            throw invalidScalar(key, expected: "boolean")
        }
        return boolean
    }

    public func optionalBoolean(_ key: String) throws -> Bool? {
        guard let value = arguments[key] else { return nil }
        guard let boolean = value.boolValue else {
            throw invalidScalar(key, expected: "boolean")
        }
        return boolean
    }

    public func requireInteger(_ key: String) throws -> Int64 {
        let value = try requiredValue(for: key)
        guard let integer = value.integerValue else {
            throw invalidScalar(key, expected: "integer")
        }
        return integer
    }

    public func optionalInteger(_ key: String) throws -> Int64? {
        guard let value = arguments[key] else { return nil }
        guard let integer = value.integerValue else {
            throw invalidScalar(key, expected: "integer")
        }
        return integer
    }

    public func requireUUID(_ key: String) throws -> UUID {
        try decodeUUID(try requireString(key), key: key)
    }

    public func optionalUUID(_ key: String) throws -> UUID? {
        guard let string = try optionalString(key) else { return nil }
        return try decodeUUID(string, key: key)
    }

    private func requiredValue(for key: String) throws -> JSONValue {
        guard let value = arguments[key], value != .null else {
            throw AriaV2InvalidArgument.missingRequired(key, path: path(key)).jsonRPCError
        }
        return value
    }

    private func invalidScalar(_ key: String, expected: String) -> JSONRPCError {
        AriaV2InvalidArgument.invalidScalar(key, expected: expected, path: path(key)).jsonRPCError
    }

    /// The spec fixes the accepted spelling by its shape (hyphenated
    /// 8-4-4-4-12 hexadecimal, either case), not by whatever the platform
    /// parser accepts, so the shape is checked before `UUID(uuidString:)`,
    /// which reads a C string and would accept text after an embedded NUL.
    /// Rust's `decode_uuid` checks the same shape first, which keeps both
    /// ports accepting and refusing the same strings. Shared with the
    /// first-party catalog's `format: "uuid"` check.
    static func hasUUIDShape(_ string: String) -> Bool {
        let groups = string.split(separator: "-", omittingEmptySubsequences: false).map(\.utf8.count)
        return groups == [8, 4, 4, 4, 12] && string.utf8.allSatisfy { byte in
            byte == UInt8(ascii: "-") || (UInt8(ascii: "0")...UInt8(ascii: "9")).contains(byte)
                || (UInt8(ascii: "a")...UInt8(ascii: "f")).contains(byte | 0x20)
        }
    }

    private func decodeUUID(_ string: String, key: String) throws -> UUID {
        guard Self.hasUUIDShape(string), let uuid = UUID(uuidString: string) else {
            throw AriaV2InvalidArgument(
                path: path(key),
                message: "Argument '\(key)' must be a UUID.",
                correction: "Provide a valid UUID; accepted input casing is normalized on output."
            ).jsonRPCError
        }
        return uuid
    }
}
