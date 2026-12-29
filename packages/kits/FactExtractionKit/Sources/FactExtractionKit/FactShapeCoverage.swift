import Foundation

public struct FactShapeCoverage: Codable, Equatable, Sendable {
    public let requestedShapeIDs: [String]
    public let coveredSpansByShape: [String: [FactSourceSpan]]
    public let unsupportedShapeIDs: [String]
    public let unattemptedShapeIDs: [String]
    public let complete: Bool

    public init(requestedShapeIDs: [String], coveredSpansByShape: [String: [FactSourceSpan]],
                unsupportedShapeIDs: [String] = [], unattemptedShapeIDs: [String] = [],
                complete: Bool) {
        self.requestedShapeIDs = requestedShapeIDs
        self.coveredSpansByShape = coveredSpansByShape
        self.unsupportedShapeIDs = unsupportedShapeIDs
        self.unattemptedShapeIDs = unattemptedShapeIDs
        self.complete = complete
    }

    private enum CodingKeys: String, CodingKey {
        case requestedShapeIDs = "requestedShapeIds"
        case coveredSpansByShape
        case unsupportedShapeIDs = "unsupportedShapeIds"
        case unattemptedShapeIDs = "unattemptedShapeIds"
        case complete
    }
}
