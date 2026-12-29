import CorpusKit
import Foundation
import PersistenceKit
import PersistenceKitSchemaMigrations
import QueueKit
import SynapseKit

func upgradeRecordedSchema(
    _ storage: any Storage, _ schema: SchemaDeclaration, admission: SchemaUpgradeAdmission, queue: QueueKit, now: Date
) async throws {
    var version = try await CorpusSchemaGate.ledgerVersion(storage, schema.kitID)
    if version == 0, try await hasLedger(storage, schema.kitID) {
        switch schema.kitID {
        case VectorStore.kitID:
            try await CorpusSchemaGate.storeUnavailable("corpus migrate: vector ledger rename") {
                try await VectorStore.prepareSchemaLedger(storage: storage)
            }
        case VectorRepresentationClaims.kitID:
            try await CorpusSchemaGate.storeUnavailable("corpus migrate: claims ledger rename") {
                try await VectorRepresentationClaims.prepareSchemaLedger(storage: storage)
            }
        default:
            return
        }
        version = try await CorpusSchemaGate.ledgerVersion(storage, schema.kitID)
    }
    guard version > 0, version < schema.version else { return }
    try await runHops(storage, schema, admission: admission, queue: queue, now: now)
}

private func runHops(
    _ storage: any Storage, _ schema: SchemaDeclaration, admission: SchemaUpgradeAdmission, queue: QueueKit, now: Date
) async throws {
    let step = "corpus migrate \(schema.kitID)"
    switch schema.kitID {
    case "CorpusKitCounts":
        try await migrateProviderCounts(storage, admission: admission, queue: queue, now: now)
    case "CorpusKitBasis":
        try await migrateBasisMeta(storage, to: schema, admission: admission, step: step)
    default:
        try await CorpusSchemaGate.storeUnavailable(step) {
            try await migrateSchema(of: storage, to: schema, admission: admission)
        }
    }
}

private func hasLedger(_ storage: any Storage, _ kitID: String) async throws -> Bool {
    for pair in CorpusSchemaGate.vectorFormerKitIDs where pair.current == kitID {
        if try await CorpusSchemaGate.ledgerVersion(storage, pair.former) > 0 { return true }
    }
    return false
}
