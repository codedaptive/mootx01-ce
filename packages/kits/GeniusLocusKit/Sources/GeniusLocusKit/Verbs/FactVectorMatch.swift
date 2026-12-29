// FactVectorMatch.swift
//
// Part of the kg-fact vector reads. Their scoring, visibility and model
// rules are in FactVectorScoring.swift's header.

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import SubstrateTypes
import SynapseKit

/// A fact scored by a vector read, with its triple and source drawer.
public struct FactVectorMatch: Sendable, Equatable, Codable {
    /// The fact's id.
    public let factID: String
    /// The fact's subject.
    public let subject: String
    /// The fact's predicate.
    public let predicate: String
    /// The fact's object.
    public let object: String
    /// The drawer the fact was drawn from, `""` for an unanchored fact.
    public let sourceDrawerID: String
    /// The best score over the fact's pairs (see the file header).
    public let score: Float
    /// The half of THIS fact that produced `score`.
    public let half: FactHalf

    /// Memberwise initializer.
    public init(factID: String, subject: String, predicate: String, object: String,
                sourceDrawerID: String, score: Float, half: FactHalf) {
        self.factID = factID
        self.subject = subject
        self.predicate = predicate
        self.object = object
        self.sourceDrawerID = sourceDrawerID
        self.score = score
        self.half = half
    }
}
