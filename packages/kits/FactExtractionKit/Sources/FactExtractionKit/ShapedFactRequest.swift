import Foundation

public struct ShapedFactRequest: Codable, Equatable, Sendable {
    public let request: FactExtractionRequest
    public let sourceRevision: FactSourceRevision
    public let catalogID: String
    public let shapeIDs: [String]
    public let languageHint: String?
    public let attribution: String?
    public let sourceContext: String?
    public let workBudget: FactWorkBudget
    /// The source's access posture, which a judge that sends text off the
    /// device checks first (`FactJudge`). In-process only: it is not encoded,
    /// and a decoded request is `.localOnly`, so nothing it names can leave
    /// the device. Default `.localOnly`.
    public var sourceAccess: FactSourceAccess = .localOnly

    public init(request: FactExtractionRequest, sourceRevision: FactSourceRevision,
                catalogID: String = FactShapeCatalog.catalogID, shapeIDs: [String],
                languageHint: String? = nil, attribution: String? = nil,
                sourceContext: String? = nil, workBudget: FactWorkBudget,
                sourceAccess: FactSourceAccess = .localOnly) {
        self.request = request
        self.sourceRevision = sourceRevision
        self.catalogID = catalogID
        self.shapeIDs = shapeIDs
        self.languageHint = languageHint
        self.attribution = attribution
        self.sourceContext = sourceContext
        self.workBudget = workBudget
        self.sourceAccess = sourceAccess
    }

    private enum CodingKeys: String, CodingKey {
        case request
        case sourceRevision
        case catalogID = "catalogId"
        case shapeIDs = "shapeIds"
        case languageHint
        case attribution
        case sourceContext
        case workBudget
    }
}
