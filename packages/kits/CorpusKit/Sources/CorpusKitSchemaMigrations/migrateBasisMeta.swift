import CorpusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

func migrateBasisMeta(
    _ storage: any Storage, to declaration: SchemaDeclaration, admission: SchemaUpgradeAdmission, step: String
) async throws {
    try await CorpusSchemaGate.storeUnavailable(step) {
        try await storage.transaction(isolation: .serializable) { transaction in
            try await migrateSchema(of: storage, to: declaration, admission: admission)
            try await fillBasisMeta(transaction.rowStore)
        }
    }
}

private func fillBasisMeta(_ rows: any RowStore) async throws {
    let firstParts = try await rows.query(
        table: "corpus_provider_basis",
        where: .eq(Column(table: "corpus_provider_basis", name: "part_index"), .int(0)),
        orderBy: [], limit: nil, offset: nil,
        columns: ["model_id", "model_version", "trained_at", "trained_chunk_count"])
    for part in firstParts {
        _ = try await rows.upsert(
            table: "corpus_provider_basis_meta", values: part.values,
            conflictColumns: ["model_id", "model_version"])
    }
}
