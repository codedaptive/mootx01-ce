import Foundation

public struct WingLexiconNeighbour: Sendable, Equatable {
    public let termID: String
    public let encodedScore: Int16
    public var score: Double { Double(encodedScore) / 1_000 }
}
