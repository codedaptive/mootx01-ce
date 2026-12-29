import Foundation
import GeniusLocusKitTestSupport
import LatticeLib
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import QueueKit
import SubstrateTypes
import Testing
@testable import GeniusLocusKit

// Shared setup for the DutyQueueRefusalTests files: the table drops, the stub subject producer and
// the always-cancelling lattice scorer the census test activates.

/// Drops `table` through a fixture kit's own 1 → 2 hop. The kit is opened at v1 with no tables first:
/// the admitted ladder runs hops only for a kit whose version the ledger already holds.
func dropStoredTable(_ table: String, on storage: any Storage) async throws {
    let kitID = "duty-failure-fixture"
    try await storage.open(schema: SchemaDeclaration(kitID: kitID, version: 1, tables: []))
    try await migrateSchema(of: storage, to: SchemaDeclaration(kitID: kitID, version: 2, tables: [],
        migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [.dropTable(name: table)])]),
        admission: mintSchemaUpgradeAdmission())
}

func dropDutyQueueTable(kit: GeniusLocusKit, handle: EstateHandle) async throws {
    let (queue, _) = try await kit.ensureDreamingQueue(for: handle)
    let backend = try #require(queue.backend as? PersistenceKitBackend)
    try await dropStoredTable("queuekit_jobs", on: backend.storage)
}

struct DutySubjectProducer: SubjectProducer {
    let pipelineVersion = "duty-test"
    func subject(forContent content: String) async throws -> String { "Test subject" }
}

func dropDutyFixtureTable(_ table: String, kit: GeniusLocusKit, handle: EstateHandle) async throws {
    try await dropStoredTable(table, on: try #require(await kit.storages[handle]))
}

struct DutyLatticeScorer: LatticeScorer {
    let packageID = "duty-test", providerRecipeID = "duty-test", policyProfileID = "test"
    let supportedLanguages: Set<String> = ["en"]
    let labelLimit = 1, inputLimit = 4_096
    func score(request: LatticeScoreRequest) async throws -> LatticeScoreResult {
        throw CancellationError()
    }
}
