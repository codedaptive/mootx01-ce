// VectorStore+SchemaLedger.swift
// The schema-version ledger identity and its rename preparation.

import PersistenceKit

extension VectorStore {

    // MARK: - Schema declaration (version 7)

    /// The kit id this store's schema-version ledger row is keyed by. The
    /// single source for `schemaDeclaration.kitID`; `formerKitIDs` lists the
    /// ids that row carried under earlier names of the kit.
    public static let kitID = "SynapseKit"

    /// Kit ids this store's ledger row may have carried before `kitID`, oldest first.
    public static let formerKitIDs: [String] = ["VectorKit"]

    public static func prepareSchemaLedger(storage: any Storage) async throws {
        try await SchemaLedgerPreparation.moveFormerRows(
            on: storage, from: formerKitIDs, to: kitID)
    }
}
