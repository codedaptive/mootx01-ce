// FDCSemanticDecision.swift

import Foundation

/// A confidence-gated hierarchy decision derived from semantic candidates.
/// `code` is never deeper than one subdivision below `mainClass`; semantic
/// evidence may choose a safe region, but it does not certify a narrow leaf.
public struct FDCSemanticDecision: Equatable, Sendable {
    public let code: String
    public let mainClass: String
    public let score: Int64
    public let runnerUpScore: Int64
    public let matchedFeatures: Int

    public init(
        code: String,
        mainClass: String,
        score: Int64,
        runnerUpScore: Int64,
        matchedFeatures: Int
    ) {
        self.code = code
        self.mainClass = mainClass
        self.score = score
        self.runnerUpScore = runnerUpScore
        self.matchedFeatures = matchedFeatures
    }
}
