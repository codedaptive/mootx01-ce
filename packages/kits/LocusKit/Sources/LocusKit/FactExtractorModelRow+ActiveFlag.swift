// FactExtractorModelRow+ActiveFlag.swift
//
// The active bit of `FactExtractorModelRow.stateBitmap`, its Bool accessor,
// and the init that carries a stored `stateBitmap` whole.

extension FactExtractorModelRow {
    /// Bit 0 of `stateBitmap`: this row is the active extraction recipe.
    public static let activeFlag: Int64 = 1 << 0

    /// Whether bit 0 (`activeFlag`) of `stateBitmap` is set.
    public var isActive: Bool { stateBitmap & Self.activeFlag != 0 }

    /// A row carrying the full stored `stateBitmap` (the decoder's path).
    init(
        recipeID: String, providerID: String, modelID: String,
        modelVersion: String, schemaVersion: String, extractorKind: String,
        maximumInputCharacters: Int, maximumFactsPerSource: Int,
        stateBitmap: Int64
    ) {
        self.recipeID = recipeID
        self.providerID = providerID
        self.modelID = modelID
        self.modelVersion = modelVersion
        self.schemaVersion = schemaVersion
        self.extractorKind = extractorKind
        self.maximumInputCharacters = maximumInputCharacters
        self.maximumFactsPerSource = maximumFactsPerSource
        self.stateBitmap = stateBitmap
    }
}
