import Foundation

public struct WingLexiconRead: Sendable, Equatable {
    public let wingID: String
    public let generation: String
    public let term: String
    public let neighbours: [WingLexiconNeighbour]
}
