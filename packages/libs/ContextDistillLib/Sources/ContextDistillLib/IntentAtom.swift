// Intent-atom layer (distill_plus_converter.py): one exact source atom.

import Foundation

// MARK: - IntentAtom

/// An indivisible, exact source span used by the intent-span candidate.
///
/// Mirrors the Python ``IntentAtom`` frozen dataclass in distill_plus_converter.py.
/// All offsets are **code-point** (unicodeScalars) positions in the original source.
public struct IntentAtom: Sendable, Equatable {

    /// Sequential identifier, 0-based.
    public let atomID: Int

    /// Code-point index of the atom's first character (inclusive).
    public let start: Int

    /// Code-point index one past the atom's last character (exclusive).
    public let end: Int

    /// Exact source slice ``source[start..<end]``.
    public let text: String

    /// Structural kind: "sentence-or-entry", "field-entry", "heading",
    /// "list-item", "paragraph", "fenced-code", "indented-code", "table",
    /// "diagram", "substantive-user-turn", "operative-request", "answer-*", etc.
    public let kind: String

    /// Casefolded speaker name; nil for non-dialogue atoms.
    public let speaker: String?

    /// IDs of atoms that must be included whenever this atom is selected.
    public let dependencies: [Int]

    /// True when this atom is unconditionally required in the output.
    public let hardRequired: Bool

    public init(
        atomID: Int,
        start: Int,
        end: Int,
        text: String,
        kind: String,
        speaker: String? = nil,
        dependencies: [Int] = [],
        hardRequired: Bool = false
    ) {
        self.atomID = atomID
        self.start = start
        self.end = end
        self.text = text
        self.kind = kind
        self.speaker = speaker
        self.dependencies = dependencies
        self.hardRequired = hardRequired
    }
}
