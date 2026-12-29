// FactLexicalMatch.swift
//
// Part of the kg-fact vector reads. Their scoring, visibility and model
// rules are in FactVectorScoring.swift's header.

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import SubstrateTypes
import SynapseKit

/// A fact scored by the lexical read `factsMatchingText`.
public struct FactLexicalMatch: Sendable, Equatable, Codable {
    /// The fact's id.
    public let factID: String
    /// The drawer the fact was drawn from, `""` for an unanchored fact.
    public let sourceDrawerID: String
    /// The BM25 score (CorpusKit `BM25Index`, the quantised impact sum).
    public let score: Double

    /// Memberwise initializer.
    public init(factID: String, sourceDrawerID: String, score: Double) {
        self.factID = factID
        self.sourceDrawerID = sourceDrawerID
        self.score = score
    }
}
