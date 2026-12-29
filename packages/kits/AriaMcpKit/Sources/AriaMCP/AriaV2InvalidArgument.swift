import Foundation
import AriaMCPWire
import ServingLib

/// The structured data carried by every v2 invalid-argument JSON-RPC error.
public struct AriaV2InvalidArgument: Sendable, Equatable {
    public let code: String
    public let path: String
    public let message: String
    public let allowed: [String]?
    public let correction: String?

    public init(
        code: String = "invalid_argument",
        path: String,
        message: String,
        allowed: [String]? = nil,
        correction: String? = nil
    ) {
        self.code = code
        self.path = Self.jsonPath(path)
        self.message = message
        self.allowed = allowed
        self.correction = correction
    }

    /// The wire form of an argument-error path: JSONPath, as
    /// DECISION_ARIA_IDENTIFIER_CONVENTIONS rules for both ports. Sites name
    /// the argument (`"mode"`, `"signal.scope"`, `"entries.tags[0]"`) and
    /// this renders it once: `$` for the arguments object (`"arguments"` or
    /// empty), `$.<path>` otherwise, and a mutually exclusive group
    /// (`"a|b"`) as the RFC 9535 union `$['a','b']`. A path that is already
    /// JSONPath (leading `$`) is kept, so the function is idempotent. It
    /// gives `|`, a leading `$` and `arguments` meaning, so it takes only
    /// paths the code writes; a member the caller named is rendered first by
    /// `jsonPathMember`.
    public static func jsonPath(_ path: String) -> String {
        if path.isEmpty || path == "arguments" { return "$" }
        if path.hasPrefix("$") { return path }
        if path.contains("|") {
            let members = path.split(separator: "|").map { "'\($0)'" }
            return "$[\(members.joined(separator: ","))]"
        }
        return "$.\(path)"
    }

    /// The JSONPath of a member named by the CALLER (an unknown key, an
    /// unknown signal field). The name is never parsed: an ASCII identifier
    /// renders as `<parent>.<name>`, anything else as RFC 9535 bracket
    /// notation `<parent>['<name>']` with `\\`, `'` and control characters
    /// escaped. So a key such as `a|b`, `$x`, `arguments` or the empty string
    /// names itself, never the arguments object or an exclusive group.
    public static func jsonPathMember(_ name: String, of parent: String = "$") -> String {
        let scalars = Array(name.unicodeScalars)
        let isShorthand = !scalars.isEmpty && scalars.allSatisfy { $0.isASCII && ($0 == "_" || $0.properties.isAlphabetic || ("0"..."9").contains($0)) }
            && !("0"..."9").contains(scalars[0])
        if isShorthand { return "\(parent).\(name)" }
        var escaped = ""
        for scalar in scalars {
            switch scalar {
            case "\\": escaped += "\\\\"
            case "'": escaped += "\\'"
            case "\u{08}": escaped += "\\b"
            case "\u{0C}": escaped += "\\f"
            case "\n": escaped += "\\n"
            case "\r": escaped += "\\r"
            case "\t": escaped += "\\t"
            case _ where scalar.value < 0x20:
                escaped += "\\u" + String(format: "%04x", scalar.value)
            default: escaped.unicodeScalars.append(scalar)
            }
        }
        return "\(parent)['\(escaped)']"
    }

    /// A caller-supplied value or name quoted in an error message, capped at
    /// 64 Unicode scalars plus `…` so an error never reflects an unbounded
    /// input. Counted in scalars, as Rust `codec::echo` counts chars.
    public static func echo(_ value: String) -> String {
        let scalars = value.unicodeScalars
        guard scalars.count > 64 else { return value }
        var view = String.UnicodeScalarView()
        view.append(contentsOf: scalars.prefix(64))
        return String(view) + "…"
    }

    /// The decoder's missing-argument error for `key`, rendered at `path`
    /// (`$.<key>` when omitted): `Missing required argument '<key>'.` with the
    /// correction `Provide a non-null value for <key>.`. Runners that check
    /// their own arguments, such as the `memory` tool, use it so the wire text
    /// has one source.
    static func missingRequired(_ key: String, path: String? = nil) -> AriaV2InvalidArgument {
        AriaV2InvalidArgument(
            path: path ?? key,
            message: "Missing required argument '\(key)'.",
            correction: "Provide a non-null value for \(key)."
        )
    }

    /// The decoder's wrong-type error for `key`, whose declared JSON type is
    /// `expected` (`"string"`, `"integer"`, `"boolean"`), rendered at `path`
    /// (`$.<key>` when omitted). The wire text is shared with the Rust codec:
    /// "an integer", "a string", "a boolean".
    static func invalidScalar(_ key: String, expected: String, path: String? = nil) -> AriaV2InvalidArgument {
        let article = expected == "integer" ? "an" : "a"
        return AriaV2InvalidArgument(
            path: path ?? key,
            message: "Argument '\(key)' must be \(article) \(expected).",
            correction: "Provide \(key) as \(article) \(expected)."
        )
    }

    public var jsonRPCError: JSONRPCError {
        var data: [String: JSONValue] = [
            "code": .string(code),
            "path": .string(path),
            "message": .string(message),
        ]
        if let allowed {
            data["allowed"] = .array(allowed.sorted().map(JSONValue.string))
        }
        if let correction {
            data["correction"] = .string(correction)
        }
        return JSONRPCError(
            code: JSONRPCErrorCode.invalidParams,
            message: message,
            data: .object(data)
        )
    }
}
