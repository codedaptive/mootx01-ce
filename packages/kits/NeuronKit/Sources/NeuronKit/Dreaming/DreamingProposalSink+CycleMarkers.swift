// DreamingProposalSink+CycleMarkers.swift
//
// The default no-op cycle markers of `DreamingProposalSink` (DreamingProposalSink.swift).

import Foundation
import GeniusLocusKit
import IntellectusLib
import SubstrateTypes

/// Default no-ops so existing sinks and test fakes compile unchanged.
/// Production (`EstateDreamingSink`) overrides both with audit-marker writes.
public extension DreamingProposalSink {
    func dreamCycleWillStart(sessionID: String, now: Date) async {}
    func dreamCycleDidEnd(sessionID: String, now: Date) async {}
}
