import FactExtractionKit
import Foundation
import ModelRuntimeKit

/// The finder loop's parameters: the 13 blanks of the ai-model-lab handover
/// (`docs/reference/loop-finder-handover.md` at c49590de, "Blanks"), read
/// from a PARAMS.json-shaped JSON object. Every blank is required and none
/// has a default: the window, the payload budget and N come from the package,
/// never from constants (S-113 (5)). Rust: `FactFinderLoopParameters` in
/// `rust-providers/src/fact_finder_loop.rs`, with the same refusal texts.
public struct FactFinderLoopParameters: Sendable, Equatable {
    /// How a local maximum qualifies as a peak.
    public enum PeakMode: String, Sendable, CaseIterable { case height, zscore }
    /// Which edges a shrink trims: `both` trims the left, then the right.
    public enum ShrinkSides: String, Sendable, CaseIterable { case left, right, both }
    /// The score a trim's drop is measured from: the previous kept span's
    /// (`step`) or the peak window's (`peak`).
    public enum DropRule: String, Sendable, CaseIterable { case step, peak }

    public let referenceCommit: String
    /// The finder window width, in finder tokens.
    public let windowTokens: Int
    /// Words between the starts of two first-wave windows.
    public let stepWords: Int
    public let peakMode: PeakMode
    public let peakHeight: Double
    public let peakProminence: Double
    public let peakZ: Double
    public let shrinkSides: ShrinkSides
    /// Words one shrink step removes from an edge.
    public let trimWords: Int
    public let dropRule: DropRule
    /// The sharp-drop threshold of a shrink step.
    public let drop: Double
    /// The whole rendered prompt budget, in extractor tokens.
    public let payloadBudget: Int
    /// The target count N per extractor input.
    public let maxTargets: Int

    /// The blanks in the handover's order, each with its ruling, as the
    /// "unfilled blanks" refusal names them.
    private static let blanks: [(name: String, ruling: String)] = [
        ("reference_commit", "S-107 (1)"), ("window_tokens", "S-105, S-106"),
        ("step_words", "Q-625-SETTING"), ("peak_mode", "Q-625-SETTING"), ("peak_height", "Q-625-SETTING"),
        ("peak_prominence", "Q-625-SETTING"), ("peak_z", "Q-625-SETTING"), ("shrink_sides", "Q-625-SETTING"),
        ("trim_words", "Q-625-SETTING"), ("drop_rule", "Q-625-SETTING"), ("drop", "Q-625-SETTING"),
        ("payload_budget", "S-77 (3), S-101"), ("max_targets", "S-109 (1)")
    ]

    /// The parameters in `data`.
    ///
    /// - Throws: `FactExtractionError.invalidRequest("invalid finder loop
    ///   parameters: <reason>")`, first failure wins (the lab's
    ///   `lab/loop_handover.py:38-66` order): not a well-formed JSON object
    ///   (`FactJSONKeys.wellFormed`, a repeated key, or another JSON value);
    ///   unknown blanks (in code-point order) and unfilled ones (missing or
    ///   null, with their rulings); an integer blank that is not an integer
    ///   literal at least 1 (`JSONIntegerLiteral.int64`, so `10.0`, `1e1` and
    ///   `true` are refused); a `reference_commit` that is not a string with a
    ///   character outside Python's `str.isspace` set; a number blank that is
    ///   not a JSON number; a negative `drop`; a mode outside its set.
    public init(data: Data) throws {
        guard FactJSONKeys.wellFormed(data), !FactJSONKeys.hasDuplicate(data),
              let object = try? JSONSerialization.jsonObject(with: data) as? [String: Any]
        else { throw Self.refusal("not a well-formed JSON object") }
        try Self.checkNames(object)
        windowTokens = try Self.integer("window_tokens", object)
        stepWords = try Self.integer("step_words", object)
        trimWords = try Self.integer("trim_words", object)
        payloadBudget = try Self.integer("payload_budget", object)
        maxTargets = try Self.integer("max_targets", object)
        guard let commit = object["reference_commit"] as? String, commit.unicodeScalars.contains(where: { !Self.pythonSpace($0) })
        else { throw Self.refusal("reference_commit must be a non-empty string") }
        referenceCommit = commit
        let drop = try Self.number("drop", object)
        self.drop = drop
        peakHeight = try Self.number("peak_height", object)
        peakProminence = try Self.number("peak_prominence", object)
        peakZ = try Self.number("peak_z", object)
        guard drop >= 0 else { throw Self.refusal("drop must not be negative or NaN") }
        peakMode = try Self.mode("peak_mode", object)
        shrinkSides = try Self.mode("shrink_sides", object)
        dropRule = try Self.mode("drop_rule", object)
    }

    private static func refusal(_ reason: String) -> FactExtractionError {
        .invalidRequest("invalid finder loop parameters: " + reason)
    }

    private static func checkNames(_ object: [String: Any]) throws {
        let known = Set(blanks.map(\.name))
        let unknown = object.keys.filter { !known.contains($0) }.sorted { $0.utf8.lexicographicallyPrecedes($1.utf8) }
        let unfilled = blanks.filter { object[$0.name] == nil || object[$0.name] is NSNull }.map { "\($0.name) (\($0.ruling))" }
        var problems: [String] = []
        if !unknown.isEmpty { problems.append("unknown blanks: " + unknown.joined(separator: ", ")) }
        if !unfilled.isEmpty { problems.append("unfilled blanks: " + unfilled.joined(separator: ", ")) }
        guard problems.isEmpty else { throw refusal(problems.joined(separator: "; ")) }
    }

    private static func integer(_ name: String, _ object: [String: Any]) throws -> Int {
        guard let value = JSONIntegerLiteral.int64(object[name]), value >= 1 else { throw refusal("\(name) must be an int at least 1") }
        return Int(value)
    }

    /// An integer or float literal; a boolean, which Foundation also reads as
    /// an `NSNumber`, is not a number here.
    private static func number(_ name: String, _ object: [String: Any]) throws -> Double {
        guard let value = object[name] as? NSNumber, CFGetTypeID(value) != CFBooleanGetTypeID()
        else { throw refusal("\(name) must be a number") }
        return value.doubleValue
    }

    /// The mode whose raw value is exactly the string's scalars.
    private static func mode<Mode: RawRepresentable & CaseIterable>(_ name: String, _ object: [String: Any]) throws -> Mode
    where Mode.RawValue == String {
        guard let text = object[name] as? String,
              let mode = Mode.allCases.first(where: { $0.rawValue.utf8.elementsEqual(text.utf8) })
        else { throw refusal("\(name) must be one of " + Mode.allCases.map(\.rawValue).joined(separator: ", ")) }
        return mode
    }

    /// Python's `str.isspace` set, which the lab's `.strip()` removes.
    private static func pythonSpace(_ scalar: Unicode.Scalar) -> Bool {
        switch scalar.value {
        case 0x09...0x0D, 0x1C...0x20, 0x85, 0xA0, 0x1680, 0x2000...0x200A, 0x2028, 0x2029, 0x202F, 0x205F, 0x3000: true
        default: false
        }
    }
}
