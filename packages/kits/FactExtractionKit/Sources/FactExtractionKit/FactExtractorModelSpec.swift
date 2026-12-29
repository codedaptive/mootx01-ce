import Foundation

/// One registered extractor recipe. Provider and model identity are separate:
/// switching either creates a new row and new extraction debt.
public struct FactExtractorModelSpec: Sendable, Codable, Equatable, Hashable {
    public let providerID: String
    public let modelID: String
    public let modelVersion: String
    public let schemaVersion: String
    public let extractorKind: FactExtractorKind
    public let maximumInputCharacters: Int
    public let maximumFactsPerSource: Int

    public init(
        providerID: String,
        modelID: String,
        modelVersion: String,
        schemaVersion: String,
        extractorKind: FactExtractorKind,
        maximumInputCharacters: Int,
        maximumFactsPerSource: Int
    ) {
        self.providerID = providerID
        self.modelID = modelID
        self.modelVersion = modelVersion
        self.schemaVersion = schemaVersion
        self.extractorKind = extractorKind
        self.maximumInputCharacters = maximumInputCharacters
        self.maximumFactsPerSource = maximumFactsPerSource
    }
}
