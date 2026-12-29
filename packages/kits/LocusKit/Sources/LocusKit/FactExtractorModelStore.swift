import Foundation
import PersistenceKit

/// The sole writer for the fact-extractor registry and activation debt.
public actor FactExtractorModelStore {
    let storage: any Storage

    public init(storage: any Storage) { self.storage = storage }

    public func active() async throws -> FactExtractorModelRow? {
        let rows = try await storage.rowStore.query(
            table: "fact_extractor_models",
            where: .bitmaskAll(Column(table: "fact_extractor_models", name: "is_active"),
                               mask: FactExtractorModelRow.activeFlag),
            orderBy: [OrderClause(column: Column(table: "fact_extractor_models", name: "recipe_id"), direction: .ascending)],
            limit: 1, offset: nil)
        return try rows.first.map(Self.row(from:))
    }

    public func all() async throws -> [FactExtractorModelRow] {
        try await storage.rowStore.query(
            table: "fact_extractor_models", where: .isTrue,
            orderBy: [OrderClause(column: Column(table: "fact_extractor_models", name: "recipe_id"), direction: .ascending)],
            limit: nil, offset: nil).map { try Self.row(from: $0) }
    }

    public func upsert(_ row: FactExtractorModelRow, preserveCompleted: Bool = false) async throws {
        try Self.validate(row)
        _ = try await storage.transaction(isolation: .serializable) { txn in
            let existing = try await txn.rowStore.query(
                table: "fact_extractor_models",
                where: .eq(Column(table: "fact_extractor_models", name: "recipe_id"), .text(row.recipeID)),
                orderBy: [], limit: 1, offset: nil).first.map(Self.row(from:))
            let invalidatesDebt = existing.map { previous in
                previous.providerID != row.providerID
                    || previous.modelID != row.modelID
                    || previous.modelVersion != row.modelVersion
                    || previous.schemaVersion != row.schemaVersion
                    || previous.isActive != row.isActive
            } ?? row.isActive

            if row.isActive {
                try await RegistryActiveBit.demote(table: "fact_extractor_models", key: "recipe_id",
                                                   flag: FactExtractorModelRow.activeFlag, in: txn.rowStore)
            }
            _ = try await txn.rowStore.upsert(
                table: "fact_extractor_models",
                values: [
                "recipe_id": .text(row.recipeID),
                "provider_id": .text(row.providerID),
                "model_id": .text(row.modelID),
                "model_version": .text(row.modelVersion),
                "schema_version": .text(row.schemaVersion),
                "extractor_kind": .text(row.extractorKind),
                "maximum_input_characters": .int(Int64(row.maximumInputCharacters)),
                "maximum_facts_per_source": .int(Int64(row.maximumFactsPerSource)),
                "is_active": .int(row.stateBitmap),
                ],
                conflictColumns: ["recipe_id"])
            return invalidatesDebt && !preserveCompleted ? try await Self.clearExtractionDebt(in: txn.rowStore) : 0
        }
    }

    /// Activating a recipe clears bits 28 and 29 on every carrier unless
    /// `preserveCompleted` is set (a rejection under the previous recipe is owed
    /// again under the new one). Old KGFacts stay auditable while the duty
    /// deterministically supersedes their projection.
    @discardableResult
    public func activate(recipeID: String, preserveCompleted: Bool = false) async throws -> Int {
        try await storage.transaction(isolation: .serializable) { txn in
            try await RegistryActiveBit.activate(table: "fact_extractor_models", key: "recipe_id", id: recipeID,
                                                 flag: FactExtractorModelRow.activeFlag, in: txn.rowStore)
            return preserveCompleted ? 0 : try await Self.clearExtractionDebt(in: txn.rowStore)
        }
    }

    /// `ext` key holding the recorded template-to-bit table.
    static let templateBitsKey = "template_bits"
    /// Highest template bit; bit 63 of the Int64 mask is the sign bit.
    static let maximumTemplateBit = 62
}
