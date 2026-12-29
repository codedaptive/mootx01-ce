import CorpusKit
import Foundation
import PersistenceKit
import PersistenceKitSchemaMigrations
import QueueKit

func migrateProviderCounts(
    _ storage: any Storage, admission: SchemaUpgradeAdmission, queue: QueueKit, now: Date
) async throws {
    let schema = CorpusProviderCountsStore.schemaDeclaration
    let owed = try await CorpusSchemaGate.storeUnavailable("corpus migrate \(schema.kitID)") {
        try await reindexRequired(queue: queue, storage: storage, now: now)
        if try await storage.tableExists("manifest") {
            return try await isReindexOwed(storage: storage)
        }
        return try await !queue.liveJobs(stream: reindexStreamID).isEmpty
    }
    guard owed else {
        throw CorpusKitError.storeUnavailable("corpus migrate counts: the counts rebuild could not be queued")
    }
    try await CorpusSchemaGate.storeUnavailable("corpus migrate \(schema.kitID)") {
        try await storage.transaction(isolation: .serializable) { transaction in
            try await migrateSchema(of: storage, to: schema, admission: admission)
            try await CorpusProviderCountsStore.invalidateAllCounts(in: transaction.rowStore)
        }
    }
}
