import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib

extension AriaV2ComposedRecallArguments {
    // MARK: Leaves

    static func kind(_ value: JSONValue, path: String) throws -> TunnelKind {
        guard let raw = value.stringValue, let match = kindNames.first(where: { $0.name == raw }) else {
            throw refuse(path, "must be a tunnel kind: " + kindNames.map(\.name).joined(separator: ", "),
                         allowed: kindNames.map(\.name))
        }
        return match.kind
    }

    static func uuid(_ value: JSONValue, path: String) throws -> String {
        guard let raw = value.stringValue, let uuid = UUID(uuidString: raw) else {
            throw refuse(path, "must be a memory UUID")
        }
        return AriaV2ArgumentDecoder.canonicalUUID(uuid)
    }

    /// An integer of at least 1. `Int64` narrows to `Int` exactly on the
    /// 64-bit targets the server builds for.
    static func positive(_ value: JSONValue, path: String) throws -> Int {
        guard let integer = value.integerValue, integer >= 1 else {
            throw refuse(path, "must be an integer of at least 1")
        }
        return Int(integer)
    }

    static func optionalPositive(_ object: [String: JSONValue], _ key: String, path: String) throws -> Int? {
        guard let value = object[key] else { return nil }
        return try positive(value, path: path)
    }

    static func requiredNumber(_ object: [String: JSONValue], _ key: String, path: String) throws -> Double {
        switch object[key] {
        case nil: throw refuse(path, "is required")
        case .some(.integer(let integer)): return Double(integer)
        case .some(.double(let double)) where double.isFinite: return double
        case .some: throw refuse(path, "must be a number")
        }
    }

    static func optionalString(_ object: [String: JSONValue], _ key: String, path: String) throws -> String? {
        guard let value = object[key] else { return nil }
        guard let string = value.stringValue else { throw refuse(path, "must be a string") }
        return string
    }

    static func optionalBool(_ object: [String: JSONValue], _ key: String, path: String) throws -> Bool? {
        guard let value = object[key] else { return nil }
        guard let bool = value.boolValue else { throw refuse(path, "must be a boolean") }
        return bool
    }

    /// An object whose keys are all in `allowed`; an unknown key is refused
    /// by its own path.
    static func strictObject(_ value: JSONValue, path: String, allowed: Set<String>) throws -> [String: JSONValue] {
        guard let object = value.objectValue else { throw refuse(path, "must be an object") }
        if let unknown = Set(object.keys).subtracting(allowed).sorted().first {
            throw refuse("\(path).\(unknown)", "is not a known argument", allowed: allowed.sorted())
        }
        return object
    }

    /// An object with exactly one key, from `allowed`: the operator form
    /// `{"<operator>": <parameters>}`.
    static func singleKey(_ value: JSONValue, path: String, allowed: Set<String>) throws -> (String, JSONValue) {
        guard let object = value.objectValue, object.count == 1, let (name, body) = object.first,
              allowed.contains(name) else {
            throw refuse(path, "must be an object with exactly one of: " + allowed.sorted().joined(separator: ", "),
                         allowed: allowed.sorted())
        }
        return (name, body)
    }

    static func refuse(_ path: String, _ message: String, allowed: [String]? = nil) -> JSONRPCError {
        AriaV2InvalidArgument(path: path, message: "Argument '\(path)' \(message).", allowed: allowed).jsonRPCError
    }
}
