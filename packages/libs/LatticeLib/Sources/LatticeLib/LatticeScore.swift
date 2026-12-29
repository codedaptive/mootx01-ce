// LatticeScore.swift

import Foundation

public struct LatticeScore: Codable, Sendable, Equatable {
    public let code: String
    public let rawScore: Double
    public let scoreKind: LatticeScoreKind
    public init(code: String, rawScore: Double, scoreKind: LatticeScoreKind) {
        self.code = code; self.rawScore = rawScore; self.scoreKind = scoreKind
    }
}
