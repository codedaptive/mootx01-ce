import Foundation

public struct WingLexiconBuildReport: Sendable, Equatable {
    public let wingID: String
    public let oldGeneration: String?
    public let newGeneration: String?
    public let covered: Int
    public let completed: Bool
    public let reason: String?
}
