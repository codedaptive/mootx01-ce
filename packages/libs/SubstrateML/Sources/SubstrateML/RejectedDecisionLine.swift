// RejectedDecisionLine.swift
//
// Part of the controlled meeting-decision grammar; the overview is in MeetingDecisionExtractor.swift.

import Foundation

/// One rejected line with its reason (deviation-only reporting).
public struct RejectedDecisionLine: Equatable, Sendable {
    public let line: Int
    public let reason: DecisionRejectReason
}
