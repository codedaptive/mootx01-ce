// FactMemoryMatch.swift
//
// Part of the kg-fact vector reads. Their scoring, visibility and model
// rules are in FactVectorScoring.swift's header.

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import SubstrateTypes
import SynapseKit

/// A drawer scored by `memoriesForFact` / `memoriesForFacts`.
public struct FactMemoryMatch: Sendable, Equatable, Codable {
    /// The drawer's id.
    public let drawerID: String
    /// The best score over the fact's halves against the drawer's spans.
    public let score: Float
    /// The fact half that produced `score`.
    public let half: FactHalf
    /// The drawer span index that produced `score`.
    public let spanIndex: UInt32

    /// Memberwise initializer.
    public init(drawerID: String, score: Float, half: FactHalf, spanIndex: UInt32) {
        self.drawerID = drawerID
        self.score = score
        self.half = half
        self.spanIndex = spanIndex
    }
}
