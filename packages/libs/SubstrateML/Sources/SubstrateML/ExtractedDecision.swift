// ExtractedDecision.swift
//
// Part of the controlled meeting-decision grammar; the overview is in MeetingDecisionExtractor.swift.

import Foundation

/// One accepted decision line, fully normalized and ready to file.
public struct ExtractedDecision: Equatable, Sendable {
    /// Entity exactly as written (canonicalization to a scoped conflict
    /// key happens at projection, not here — the extractor preserves
    /// the author's spelling for the KGFact subject).
    public let entity: String
    /// Canonical dimension (the registered rule's spelling).
    public let dimension: String
    /// The registered rule that accepted the value.
    public let ruleID: String
    /// Value exactly as written (the KGFact object).
    public let rawValue: String
    /// The rule-normalized typed value (proof-grade bytes).
    public let normalizedValue: TypedConflictValue
    /// For the `Replaces decision <id>:` form — the replaced result or
    /// fact id; nil for the other forms.
    public let replacesID: String?
    /// 1-based line number in the transcript.
    public let line: Int
}
