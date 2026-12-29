// MeetingDecisionExtraction.swift
//
// Part of the controlled meeting-decision grammar; the overview is in MeetingDecisionExtractor.swift.

import Foundation

/// One transcript's extraction outcome.
public struct MeetingDecisionExtraction: Equatable, Sendable {
    public let decisions: [ExtractedDecision]
    /// Lines that LOOKED like decision lines (matched a form prefix)
    /// but were rejected. Ordinary prose lines are not listed.
    public let rejected: [RejectedDecisionLine]
}
