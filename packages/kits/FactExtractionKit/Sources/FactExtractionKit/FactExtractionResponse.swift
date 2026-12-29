import Foundation

/// Provider response stamped with the recipe that produced it.
public struct FactExtractionResponse: Sendable, Codable, Equatable {
    public let sourceDigest: String
    public let providerID: String
    public let modelID: String
    public let modelVersion: String
    public let schemaVersion: String
    public let candidates: [FactCandidate]

    public init(
        sourceDigest: String,
        providerID: String,
        modelID: String,
        modelVersion: String,
        schemaVersion: String,
        candidates: [FactCandidate]
    ) {
        self.sourceDigest = sourceDigest
        self.providerID = providerID
        self.modelID = modelID
        self.modelVersion = modelVersion
        self.schemaVersion = schemaVersion
        self.candidates = candidates
    }

    private enum CodingKeys: String, CodingKey {
        case sourceDigest
        case providerID = "providerId"
        case modelID = "modelId"
        case modelVersion
        case schemaVersion
        case candidates
    }
}
