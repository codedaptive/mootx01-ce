// LatticeCodeState.swift
//
// Three-state classification of an FDC code presented to EideticLib:
//
//   - malformed: the string does not match the FDC code grammar
//   - known:     the string is well-formed and present in the
//                caller's known set
//   - pending:   the string is well-formed but not in the caller's
//                known set. It is accepted and round-trips intact.

import Foundation

/// The state of a candidate FDC code relative to the caller's known set.
/// Codable, so a pending code round-trips unchanged through storage. The
/// JSON wire form is `{"state":"<malformed|known|pending>","code":"<raw>"}`,
/// identical to the Rust port's serde form (SPEC I-11).
public enum LatticeCodeState: Sendable, Hashable, Codable {

    /// The string does not match the FDC code grammar. The associated
    /// value preserves the original input for error reporting.
    case malformed(String)

    /// Well-formed and in the caller's known set. The associated value
    /// is the code itself. EideticLib does not resolve labels.
    case known(String)

    /// Well-formed but not in the caller's known set. Consumers must
    /// accept the code and round-trip it unchanged.
    case pending(String)

    /// The original input string, regardless of state. Lets
    /// storage layers round-trip the value without unpacking.
    public var rawCode: String {
        switch self {
        case let .malformed(c), let .known(c), let .pending(c):
            return c
        }
    }

    /// True when the code passed the grammar check. False only
    /// for `.malformed`.
    public var isWellFormed: Bool {
        switch self {
        case .malformed: return false
        case .known, .pending: return true
        }
    }

    // MARK: Codable (explicit)

    // The synthesized Codable for an enum with associated values writes
    // `{"pending":{"_0":"..."}}`. That form is not the Rust port's, so a
    // pending code stored by one port could not be read by the other. The
    // explicit encoding below writes the adjacently tagged form Rust's
    // `#[serde(tag = "state", content = "code")]` produces.

    private enum CodingKeys: String, CodingKey {
        case state
        case code
    }

    /// The `state` tag values, lowercase to match Rust's `rename_all`.
    private enum StateTag: String {
        case malformed
        case known
        case pending
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        let tagText = try container.decode(String.self, forKey: .state)
        let code = try container.decode(String.self, forKey: .code)
        guard let tag = StateTag(rawValue: tagText) else {
            throw DecodingError.dataCorruptedError(
                forKey: .state,
                in: container,
                debugDescription: "unknown LatticeCodeState tag \(tagText.debugDescription)"
            )
        }
        switch tag {
        case .malformed: self = .malformed(code)
        case .known: self = .known(code)
        case .pending: self = .pending(code)
        }
    }

    public func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        let tag: StateTag
        switch self {
        case .malformed: tag = .malformed
        case .known: tag = .known
        case .pending: tag = .pending
        }
        try container.encode(tag.rawValue, forKey: .state)
        try container.encode(rawCode, forKey: .code)
    }
}

/// The FDC code grammar in EideticLib. Pure Swift, no canon access.
///
/// Parallels LatticeLib's `Code.isWellFormed(_:)`. `classifyLatticeCode`
/// uses this copy so it can check a code's shape without the canon.
/// `Tests/SharedVectors/grammar_vectors.json` pins both implementations to
/// the same answers in both ports (SPEC I-8); change them together.
public enum LatticeCodeGrammar {

    /// Maximum digits permitted after the decimal point. Must equal
    /// LatticeLib's `Code.maxExtensionDigits` (8).
    public static let maxExtensionDigits: Int = 8

    /// True if `code` matches the FDC code grammar: three ASCII digits,
    /// optionally followed by a dot and up to `maxExtensionDigits` ASCII
    /// digits.
    public static func isWellFormed(_ code: String) -> Bool {
        let parts = code.split(
            separator: ".",
            maxSplits: 1,
            omittingEmptySubsequences: false
        )
        guard let integerSub = parts.first else { return false }
        let integerPart = String(integerSub)
        guard integerPart.count == 3,
              integerPart.allSatisfy({ $0.isASCII && $0.isNumber }) else {
            return false
        }
        if parts.count == 1 {
            return true
        }
        let extensionPart = String(parts[1])
        guard !extensionPart.isEmpty,
              extensionPart.count <= maxExtensionDigits,
              extensionPart.allSatisfy({ $0.isASCII && $0.isNumber }) else {
            return false
        }
        return true
    }
}
