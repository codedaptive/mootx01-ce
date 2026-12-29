import Foundation

public struct FactQualificationScore: Codable, Equatable, Sendable {
    public let shapeID: String
    public let score: Double
    public init(shapeID: String, score: Double) { self.shapeID = shapeID; self.score = score }
}
