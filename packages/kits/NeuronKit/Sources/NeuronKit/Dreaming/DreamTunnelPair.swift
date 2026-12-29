// DreamTunnelPair.swift
//
// One ALPHA pair `DreamingDaemon` (DreamingDaemon.swift) sends to `DreamingProposalSink.writeDreamedTunnels`.

import Foundation
import GeniusLocusKit
import IntellectusLib
import SubstrateTypes

/// A passing REM-ALPHA drawer pair, in the decision core's canonical order.
/// Tunnel IDs are minted by the production sink, not the deterministic daemon.
public struct DreamTunnelPair: Sendable, Equatable {
    public let sourceDrawerID: String
    public let targetDrawerID: String

    public init(sourceDrawerID: String, targetDrawerID: String) {
        self.sourceDrawerID = sourceDrawerID
        self.targetDrawerID = targetDrawerID
    }
}
