import Foundation

/// One matched memory and its partial-cue score.
public struct CueMatch: Sendable, Equatable, Codable {
    public let id: String
    public let score: Double
    public init(id: String, score: Double) {
        self.id = id
        self.score = score
    }
}
