import Foundation
import AriaMCPWire
import ServingLib

/// Strict shared decoding for v2 argument objects.  Family request types own
/// their domain rules; this decoder owns object shape, keys, scalar types, and
/// canonical UUID acceptance.
public struct AriaV2ArgumentDecoder: Sendable {
    public let arguments: [String: JSONValue]
    /// The JSONPath of the object being decoded: `$` for a tool's arguments,
    /// `$.entries[0]` for a nested element. Every error path this decoder
    /// raises is rooted here, so a nested element's fault names its full
    /// path (`$.entries[0].key`).
    public let parentPath: String

    public init(_ value: JSONValue, allowedKeys: Set<String>, parentPath: String = "$") throws {
        self.parentPath = parentPath
        guard let arguments = value.objectValue else {
            throw AriaV2InvalidArgument(
                path: parentPath,
                message: "arguments must be a JSON object",
                allowed: allowedKeys.sorted(),
                correction: "Pass an object whose keys are declared by this tool."
            ).jsonRPCError
        }

        if let key = Self.undeclaredKeys(arguments.keys, declared: allowedKeys).first {
            throw AriaV2InvalidArgument(
                path: AriaV2InvalidArgument.jsonPathMember(key, of: parentPath),
                message: "Unknown argument '\(AriaV2InvalidArgument.echo(key))'.",
                allowed: allowedKeys.sorted(),
                correction: "Remove the argument or use one of the declared keys."
            ).jsonRPCError
        }
        self.arguments = arguments
    }

    /// The keys in `keys` that are not declared, in UTF-8 byte order
    /// (equivalently, Unicode scalar order), the order Rust's `BTreeMap`
    /// iterates in. A key is declared only when its UTF-8 bytes equal a
    /// declared key's bytes. Swift `String` equality, `Set` and `Dictionary`
    /// compare canonically equivalent forms (`"top\u{212A}" == "topK"`, the
    /// Kelvin sign), so a String-keyed allowlist would admit a spelling the
    /// Rust port (byte comparison) refuses; every v2 allowlist goes through
    /// this function or `declaresExactly` instead.
    public static func undeclaredKeys(_ keys: some Sequence<String>, declared: some Sequence<String>) -> [String] {
        let declaredBytes = Set(declared.map { Array($0.utf8) })
        return keys.filter { !declaredBytes.contains(Array($0.utf8)) }
            .sorted { $0.utf8.lexicographicallyPrecedes($1.utf8) }
    }

    /// True when `keys` and `declared` are the same set compared on UTF-8
    /// bytes (see `undeclaredKeys`).
    public static func declaresExactly(_ keys: some Sequence<String>, _ declared: some Sequence<String>) -> Bool {
        Set(keys.map { Array($0.utf8) }) == Set(declared.map { Array($0.utf8) })
    }

    public func has(_ key: String) -> Bool {
        arguments[key] != nil
    }

    /// `relative` (a code-written path such as `"tags[0]"` or a group
    /// `"a|b"`) rendered as JSONPath under `parentPath`.
    public func path(_ relative: String) -> String {
        let rendered = AriaV2InvalidArgument.jsonPath(relative)
        return parentPath + rendered.dropFirst()
    }

    /// Requires exactly one supplied key from a mutually exclusive group.
    public func requireExactlyOne(of keys: [String]) throws -> String {
        let supplied = keys.filter { arguments[$0] != nil }
        guard supplied.count == 1, let key = supplied.first else {
            throw AriaV2InvalidArgument(
                code: "conflicting_arguments",
                path: path(keys.sorted().joined(separator: "|")),
                message: "Provide exactly one of \(keys.sorted().joined(separator: ", ")).",
                allowed: keys.sorted(),
                correction: "Remove the conflicting argument or provide one required argument."
            ).jsonRPCError
        }
        return key
    }

    public static func canonicalUUID(_ uuid: UUID) -> String {
        uuid.uuidString.lowercased()
    }
}
