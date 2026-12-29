import Foundation

/// The durable classification written into `KGFact.operationalBitmap`.
public enum FactExtractorKind: String, Sendable, Codable, CaseIterable {
    case foundationModel
    case specializedModel
}
