import Foundation
import PersistenceKit
import SubstrateTypes

extension CorpusIngestAccountingSchema {
    /// Structural marker read only. Existing declarations must already be registered
    /// on this handle; a READY row is not proof of a resident installation.
    static func bootstrapNeeded(storage: any Storage) async throws -> Bool {
        switch try await storage.schemaLedgerVersion(for: schemaDeclaration.kitID) {
        case .absent, .version(0):
            return true
        case .version(1):
            return try await readCheckpoint(
                scopeKind: "estate", resourceID: "", from: storage.rowStore)?.maintenanceState != "ready"
        case .version(let version):
            throw CorpusKitError.decodingFailure("Unsupported ingest-accounting schema version \(version)")
        }
    }

    /// Read one exact checkpoint through the caller's view without repair or registration.
    static func readCheckpoint(
        scopeKind: String, resourceID: String, from rows: any RowStore
    ) async throws -> CorpusAccountingCheckpoint? {
        let selected = try await rows.query(
            table: checkpoints,
            where: .and([
                .eq(Column(table: checkpoints, name: "scope_kind"), .text(scopeKind)),
                .eq(Column(table: checkpoints, name: "resource_id"), .text(resourceID)),
            ]), orderBy: [], limit: nil, offset: nil)
        guard selected.count <= 1 else {
            throw CorpusKitError.decodingFailure("Duplicate ingest-accounting checkpoint")
        }
        guard let row = selected.first else { return nil }
        let checkpoint = try decodeCheckpoint(row)
        guard checkpoint.scopeKind == scopeKind,
              checkpoint.resourceID.utf8.elementsEqual(resourceID.utf8) else {
            throw CorpusKitError.decodingFailure("Checkpoint differs from requested key")
        }
        return checkpoint
    }

    /// Inventory ALL current model tokens, including retired highwaters. The caller
    /// supplies transaction rows; historical snapshot frames are validated, not reused.
    static func readSnapshot(from rows: any RowStore) async throws -> CorpusAccountingSnapshot {
        let inventory = try await rows.query(
            table: checkpoints, where: .isTrue, orderBy: [], limit: nil, offset: nil)
        var estate: CorpusAccountingCheckpoint?
        var resources: [CorpusAccountingResourceToken] = []
        for row in inventory {
            let checkpoint = try decodeCheckpoint(row)
            if checkpoint.scopeKind == "estate" {
                guard estate == nil else {
                    throw CorpusKitError.decodingFailure("Duplicate estate checkpoint")
                }
                estate = checkpoint
            } else {
                resources.append(CorpusAccountingResourceToken(
                    modelID: checkpoint.resourceID, accountingEpoch: checkpoint.accountingEpoch,
                    revision: checkpoint.revision, modelVersions: checkpoint.modelVersions))
            }
        }
        guard let estate else {
            guard resources.isEmpty,
                  try await rows.count(table: "corpus_ingest_work", where: nil) == 0,
                  try await rows.count(table: "corpus_ingest_model_work", where: nil) == 0 else {
                throw CorpusKitError.decodingFailure("Orphaned accounting metadata without an estate checkpoint")
            }
            throw CorpusKitError.ingestAccountingMaintenanceRequired
        }
        guard estate.accountingEpoch > 0,
              resources.allSatisfy({ $0.accountingEpoch > 0 }) else {
            throw CorpusKitError.ingestAccountingMaintenanceRequired
        }
        resources.sort { $0.modelID.utf8.lexicographicallyPrecedes($1.modelID.utf8) }
        for index in resources.indices.dropFirst() {
            try checkIdentity(resources[index].modelID, after: resources[index - 1].modelID)
        }
        return CorpusAccountingSnapshot(
            estateEpoch: estate.accountingEpoch, estateRevision: estate.revision, resources: resources)
    }

    private static func decodeCheckpoint(_ row: StorageRow) throws -> CorpusAccountingCheckpoint {
        let scope = try text(row, "scope_kind")
        let resource = try text(row, "resource_id")
        guard (scope == "estate" && resource.isEmpty) || (scope == "model" && !resource.isEmpty) else {
            throw CorpusKitError.decodingFailure("Invalid accounting checkpoint key")
        }
        let bootstrap = try nonnegative(integer(row, "bootstrap_version"))
        let epoch = try nonnegative(integer(row, "accounting_epoch"))
        let revision = try nonnegative(integer(row, "revision"))
        let sequence = try nonnegative(integer(row, "last_admission_sequence"))
        let state = try text(row, "maintenance_state")
        switch state {
        case "unbootstrapped":
            guard bootstrap == 0, epoch == 0, revision == 0, sequence == 0 else {
                throw CorpusKitError.decodingFailure("Invalid unbootstrapped accounting counters")
            }
        case "building", "durable", "retired":
            guard bootstrap == 0, epoch > 0, revision > 0 else {
                throw CorpusKitError.decodingFailure("Invalid incomplete accounting counters")
            }
        case "ready":
            guard bootstrap == 1, epoch > 0, revision > 0 else {
                throw CorpusKitError.decodingFailure("Invalid ready accounting counters")
            }
        default:
            throw CorpusKitError.decodingFailure("Unknown accounting maintenance state")
        }
        let bindings = try decodeBindings(blob(row, "model_versions"))
        guard scope != "estate" || bindings.isEmpty,
              scope != "model" || sequence == 0 else {
            throw CorpusKitError.decodingFailure("Invalid checkpoint bindings or admission sequence for scope")
        }
        let snapshotBytes = try blob(row, "snapshot")
        let snapshot: CorpusAccountingSnapshot?
        if state == "unbootstrapped" {
            guard snapshotBytes.isEmpty else {
                throw CorpusKitError.decodingFailure("Unbootstrapped checkpoint has a stored snapshot")
            }
            snapshot = nil
        } else {
            snapshot = try decodeSnapshot(snapshotBytes)
        }
        return CorpusAccountingCheckpoint(
            scopeKind: scope, resourceID: resource, bootstrapVersion: bootstrap,
            accountingEpoch: epoch, revision: revision, lastAdmissionSequence: sequence,
            maintenanceState: state, modelVersions: bindings, snapshot: snapshot,
            updatedAt: try timestamp(row, "updated_at"))
    }
}
