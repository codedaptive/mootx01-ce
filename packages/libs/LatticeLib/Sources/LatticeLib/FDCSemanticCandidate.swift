// FDCSemanticCandidate.swift

import Foundation

public struct FDCSemanticCandidate: Equatable, Sendable {
    public let code: String
    public let score: Int64
    public let matchedFeatures: Int

    public init(code: String, score: Int64, matchedFeatures: Int) {
        self.code = code
        self.score = score
        self.matchedFeatures = matchedFeatures
    }
}
