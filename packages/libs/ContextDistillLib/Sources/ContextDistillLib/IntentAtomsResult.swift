// Intent-atom layer (distill_plus_converter.py): the result of intentAtoms.

import Foundation

// MARK: - IntentAtomsResult

/// Result of ``intentAtoms(_:)``.
///
/// `@unchecked Sendable` because `modeExtras` is `[String: Any]` (Foundation types,
/// all immutable after construction).  The value is never mutated after init.
public struct IntentAtomsResult: @unchecked Sendable {
    /// All atoms produced for the source.
    public let atoms: [IntentAtom]
    /// Atom IDs that must appear in the output unconditionally.
    public let hardIDs: Set<Int>
    /// Atom IDs required for query-term coverage.
    public let coverageIDs: Set<Int>
    /// Unsupported shape descriptions encountered.
    public let unsupported: [String]
    /// Mode string: "document", "genuine-dialogue", "document-exchange",
    /// or "embedded-transcript".
    public let mode: String
    /// Mode-specific extra fields spread into ``selection_details``.
    ///
    /// Mirrors the extra keys Python's ``_intent_atoms`` returns in its 5th element:
    /// - "embedded-transcript": embedded_user_fact_count, embedded_assistant_turn_count,
    ///   embedded_context_line_count, embedded_line_prefix_count
    /// - "document-exchange": query_terms ([String]), protected_document_structure (Bool),
    ///   derived_answer_omitted ([String: Any])
    /// - "genuine-dialogue": discarded_turns ([[String: Any]])
    /// - "document": (empty)
    public let modeExtras: [String: Any]
}
