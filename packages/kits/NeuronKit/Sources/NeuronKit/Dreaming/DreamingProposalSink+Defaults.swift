// DreamingProposalSink+Defaults.swift
//
// The default no-op tunnel writes of `DreamingProposalSink` (DreamingProposalSink.swift).

import Foundation
import GeniusLocusKit
import IntellectusLib
import SubstrateTypes

public extension DreamingProposalSink {
    /// Default: no-op — fakes that do not test OMEGA retirement do not need
    /// to track retired tunnels. Override in production adapter.
    func retireTunnel(id: String, changedBy: String, now: Date) async throws {}

    /// Default: no-op for sinks that do not persist dreamed tunnels.
    /// Production adapters provide the estate write.
    func writeDreamedTunnels(_ pairs: [DreamTunnelPair], changedBy: String, now: Date) async throws {}
}
