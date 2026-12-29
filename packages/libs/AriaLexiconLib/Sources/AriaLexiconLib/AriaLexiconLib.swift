// AriaLexiconLib.swift
//
// The words of the ARIA grammar and their relationships, with no
// behavior of its own beyond pure lookups over them. The verb count is fixed at nine and the adjective category
// count at four (spec invariants I-7, I-8).

public enum AriaLexiconLib {
    /// The grammar, stated. The contract every consumer composes.
    public static let grammar =
        "Every call is one verb applied to a noun, optionally constrained by adjectives."
}
