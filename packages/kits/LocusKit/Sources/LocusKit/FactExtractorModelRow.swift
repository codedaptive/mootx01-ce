import Foundation
import PersistenceKit

/// One `fact_extractor_models` registry row. The row is deliberately model-
/// runtime neutral; provider targets translate it into their contract spec.
public struct FactExtractorModelRow: Sendable, Equatable, Codable {
    public let recipeID: String
    public let providerID: String
    public let modelID: String
    public let modelVersion: String
    public let schemaVersion: String
    public let extractorKind: String
    public let maximumInputCharacters: Int
    public let maximumFactsPerSource: Int
    /// The Int64 bitmap read from and written to the `is_active` column.
    /// Assigned bits: bit 0 = active (`activeFlag`, this row is the active
    /// recipe). Every other bit is reserved; bit 63 is never assigned.
    /// This list is the ledger block for the column; the bit-ledger table in
    /// LocusKit's AGENTS.md points here.
    public let stateBitmap: Int64

    /// A row whose `stateBitmap` holds `activeFlag` alone when `isActive`.
    public init(
        recipeID: String, providerID: String, modelID: String,
        modelVersion: String, schemaVersion: String, extractorKind: String,
        maximumInputCharacters: Int, maximumFactsPerSource: Int,
        isActive: Bool = false
    ) {
        self.init(
            recipeID: recipeID, providerID: providerID, modelID: modelID,
            modelVersion: modelVersion, schemaVersion: schemaVersion, extractorKind: extractorKind,
            maximumInputCharacters: maximumInputCharacters, maximumFactsPerSource: maximumFactsPerSource,
            stateBitmap: isActive ? Self.activeFlag : 0)
    }
}
