#if GLK_MIGRATION_V1_0_TO_V1_1
// GeniusLocusKit+SharedContentProtectedBaseline.swift

import CorpusKit
import CorpusKitProviders
import Foundation
import MootProductIdentity
import GeniusLocusKit
import LocusKit
import OSLog
import PersistenceKit
import PersistenceKitSchemaMigrations
import SynapseKit

extension GeniusLocusKit {
    /// Protected-state baseline: drawers (canonical), associations, and
    /// the NON-legacy vector rows (shared/unrelated representations).
    /// hlc/created_at style wall-clock columns are excluded so the folds
    /// compare across capture instants.
    func protectedBaseline(
        storage: any Storage, admission: SchemaUpgradeAdmission?, legacyVectorKeys: Set<String>
    ) async throws -> [String: String] {
        var baseline: [String: String] = [:]
        let inventory = try await DatabaseInventory.capture(
            storage: storage,
            tables: ["drawers", "associations"],
            excludingColumns: [:])
        for entry in inventory { baseline[entry.table] = entry.contentFold }
        baseline["vectors:protected"] = try await protectedVectorsFold(
            storage: storage, admission: admission, legacyVectorKeys: legacyVectorKeys)
        return baseline
    }

    /// Order-independent fold over the NON-legacy vector rows' logical
    /// bytes (surrogate id excluded — it churns on upsert by design).
    func protectedVectorsFold(
        storage: any Storage, admission: SchemaUpgradeAdmission?, legacyVectorKeys: Set<String>
    ) async throws -> String {
        try await migrateSchema(of: storage, to: VectorStore.schemaDeclaration, admission: admission)
        let rows = try await storage.rowStore.query(
            table: "vectors", where: nil, orderBy: [], limit: nil, offset: nil)
        guard !rows.isEmpty else { return "0000000000000000" }
        let workerCount = min(max(1, ProcessInfo.processInfo.activeProcessorCount), rows.count)
        let rowsPerWorker = max(1, (rows.count + workerCount - 1) / workerCount)
        let combined = await withTaskGroup(of: UInt64.self, returning: UInt64.self) { group in
            for start in stride(from: 0, to: rows.count, by: rowsPerWorker) {
                let end = min(start + rowsPerWorker, rows.count)
                group.addTask {
                    var local: UInt64 = 0
                    for row in rows[start..<end] {
                        guard case let .text(itemID)? = row["item_id"],
                              case let .int(vectorIndex)? = row["vector_index"],
                              case let .text(modelID)? = row["model_id"] else { continue }
                        let key = "\(itemID)|\(vectorIndex)|\(modelID)"
                        guard !legacyVectorKeys.contains(key) else { continue }
                        let encoded = DatabaseInventory.canonicalRowEncoding(
                            row, excluding: ["id"])
                        var h: UInt64 = 14_695_981_039_346_656_037
                        for byte in encoded.utf8 {
                            h = (h ^ UInt64(byte)) &* 1_099_511_628_211
                        }
                        local = local &+ h
                    }
                    return local
                }
            }
            var total: UInt64 = 0
            for await partial in group { total = total &+ partial }
            return total
        }
        return String(format: "%016llx", combined)
    }
}
#endif
