// TopologyFactInput.swift
//
// One KGFact descriptor `NeuronKit.graphTopology` (TopologyAnalysis.swift) reads.

import CoreFoundation
import Foundation
import OSLog
import SubstrateML

/// One KGFact, reduced to the shared-subject bonding inputs.
public struct TopologyFactInput: Sendable, Equatable {
    public let subject: String
    public let sourceDrawerID: String

    public init(subject: String, sourceDrawerID: String) {
        self.subject = subject; self.sourceDrawerID = sourceDrawerID
    }
}
