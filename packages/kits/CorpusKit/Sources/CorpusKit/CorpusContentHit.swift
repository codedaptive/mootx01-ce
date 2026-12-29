// CorpusContentHit.swift
// One recall result of the content engine: a canonical content ID and its scores.
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import SynapseKit
import Synchronization

/// One recall result: a canonical content ID plus fused score. The caller
/// hydrates content from the canonical store (Drawers in GLK) — the
/// engine never returns copied text.
public struct CorpusContentHit: Sendable, Equatable {
    public let id: CorpusContentID
    public let score: Float
    public let keywordScore: Float?
    public let vectorScore: Float?
    /// Present only in standalone passage mode (the best-scoring passage).
    public let evidence: CorpusEvidence?

    public init(
        id: CorpusContentID, score: Float, keywordScore: Float?,
        vectorScore: Float?, evidence: CorpusEvidence? = nil
    ) {
        self.id = id
        self.score = score
        self.keywordScore = keywordScore
        self.vectorScore = vectorScore
        self.evidence = evidence
    }
}
