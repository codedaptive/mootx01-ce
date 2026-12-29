import Foundation

public struct FactShapeCapability: Codable, Equatable, Sendable {
    public let shapeIDs: [String]
    public let languages: [String]
    public let textOnly: Bool
    public let maximumInputTokens: Int
    public let supportedAssertionKinds: [FactAssertionKind]
    public let templateAdapterID: String

    public init(shapeIDs: [String], languages: [String], textOnly: Bool,
                maximumInputTokens: Int, supportedAssertionKinds: [FactAssertionKind],
                templateAdapterID: String) {
        self.shapeIDs = shapeIDs
        self.languages = languages
        self.textOnly = textOnly
        self.maximumInputTokens = maximumInputTokens
        self.supportedAssertionKinds = supportedAssertionKinds
        self.templateAdapterID = templateAdapterID
    }

    private enum CodingKeys: String, CodingKey {
        case shapeIDs = "shapeIds"
        case languages
        case textOnly
        case maximumInputTokens
        case supportedAssertionKinds
        case templateAdapterID = "templateAdapterId"
    }
}
