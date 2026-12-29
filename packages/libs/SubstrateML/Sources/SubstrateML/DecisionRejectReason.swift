// DecisionRejectReason.swift
//
// Part of the controlled meeting-decision grammar; the overview is in MeetingDecisionExtractor.swift.

import Foundation

/// Why a line resolved to Unknown. Stable spellings — these appear in
/// extraction reports and tests.
public enum DecisionRejectReason: String, Equatable, Sendable {
    /// The entity slot is a pronoun ("he", "they", "it", ...).
    case pronounEntity = "pronoun_entity"
    /// The dimension has no registered rule: the registry lookup returns
    /// nil, and nil never proves.
    case unregisteredDimension = "unregistered_dimension"
    /// The rule's normalizer refused the value (ambiguous date,
    /// out-of-set enum token, malformed number).
    case parseAmbiguous = "parse_ambiguous"
    /// The line carries a quoted span — reported text, not a decision.
    case quotedSpan = "quoted_span"
    /// Hypothetical/reported-speech marker (if/would/might/reportedly/
    /// according to).
    case hypotheticalMarker = "hypothetical_marker"
    /// More than one `=` on the line.
    case multipleEquals = "multiple_equals"
    /// The line matches no accepted form at all.
    case noGrammarMatch = "no_grammar_match"
}
