#if GLK_MIGRATION_V1_0_TO_V1_1
// GeniusLocusKit+SharedContentLegacyInventory.swift

import CorpusKit
import CorpusKitProviders
import Foundation
import MootProductIdentity
import GeniusLocusKit
import LocusKit
import OSLog
import PersistenceKit
import SynapseKit

extension GeniusLocusKit {
    /// Attach the existing owner's schema to clear rows without retiring its table.
    /// Skip absent tables so cleanup creates neither a table nor an owner ledger row.
    func clearLegacyRemovedSources(
        storage: any Storage, state: SharedContentMigrationState
    ) async throws {
        do {
            guard try await storage.tableExists("removed_sources") else { return }
            try await storage.openExisting(schema: RemovedSourceStore.schemaDeclaration)
            try await RemovedSourceStore(storage: storage).deleteAll()
        } catch {
            throw SharedContentMigrationError.storageFailure(state: state, reason: errorText(error))
        }
    }

    func legacySourceIDs(storage: any Storage) async throws -> [String] {
        let rows = try await storage.rowStore.query(
            table: "chunks", where: nil, orderBy: [], limit: nil, offset: nil)
        var out: Set<String> = []
        for row in rows {
            if case let .text(sourceID)? = row["source_id"] { out.insert(sourceID) }
        }
        return out.sorted()
    }

    func legacyChunkIDs(storage: any Storage) async throws -> [String] {
        let rows = try await storage.rowStore.query(
            table: "chunks", where: nil, orderBy: [], limit: nil, offset: nil)
        var out: [String] = []
        for row in rows {
            if case let .uuid(id)? = row["id"] {
                out.append(id.uuidString)
            } else if case let .text(id)? = row["id"] {
                out.append(id.uppercased())
            }
        }
        return out.sorted()
    }

    /// Exact vector keys whose item_id is a legacy chunk ID — the ONLY
    /// vectors the migration may delete. Drawer-keyed rows (same model or
    /// not) are shared/retained representations and are never touched.
    func legacyVectorKeys(
        storage: any Storage, chunkIDs: Set<String>
    ) async throws -> [String] {
        let rows = try await storage.rowStore.query(
            table: "vectors", where: nil, orderBy: [], limit: nil, offset: nil)
        var out: [String] = []
        for row in rows {
            guard case let .text(itemID)? = row["item_id"],
                  chunkIDs.contains(itemID.uppercased()),
                  case let .int(vectorIndex)? = row["vector_index"],
                  case let .text(modelID)? = row["model_id"] else { continue }
            out.append("\(itemID)|\(vectorIndex)|\(modelID)")
        }
        return out.sorted()
    }
}
#endif
