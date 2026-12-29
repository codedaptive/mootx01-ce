#if GLK_MIGRATION_V1_9_TO_V1_10
import Foundation
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

/// Historical code, compiled only by upgrade-capable hosts. The matrices are
/// regenerated, not converted. Only calibration observations survive the BLOB.
public enum MatrixRecordMigration {
    public static let legacySchema = SchemaDeclaration(kitID: "GeniusLocusKitMatrix", version: 1, tables: [
        TableDeclaration(name: "matrix_snapshot", columns: [
            .text("estate_id"), .int("schema_version"), .blob("snapshot"),
            .text("last_hlc"), .timestamp("updated_at"), .json("ext", nullable: true)
        ], primaryKey: ["estate_id"])
    ])
    /// The retiring declaration: one hop that drops the snapshot table.
    /// Internal so the target's ladder test reaches it (PERSISTENCEKIT_SPEC I-7).
    static let retiredSchema = SchemaDeclaration(kitID: "GeniusLocusKitMatrix", version: 2,
        tables: [], migrations: [Migration(fromVersion: 1, toVersion: 2,
            operations: [.dropTable(name: "matrix_snapshot")])])

    @discardableResult
    package static func run(storage: any Storage, estateID: UUID, admission: SchemaUpgradeAdmission?, now: Date,
                           limits requestedLimits: MatrixRefreshLimits = .init()) async throws -> Bool {
        _ = try requireSchemaUpgradeAdmission(admission)
        // Sized to what the disk actually holds, never smaller than the
        // caller-supplied floor. `cells` has no cheap exact count without
        // building the tier (chicken-and-egg — the worker computes it), so it
        // is bounded by a generous multiple of the two counts that DO have a
        // cheap COUNT(*): the F/O/C/T maps are keyed by field- and row-pairs
        // that co-occur within the audit trail, not by the full cross-product
        // of every row against every other row, so a small constant factor
        // over (audit events + source rows) covers real corpora with room to
        // spare. If a future estate's cell count grows faster than this
        // factor accounts for, that is itself a "the estate is absurd, not
        // that the migration is broken" backstop question — same posture as
        // `lsaRetrainingDocumentBackstop`.
        //
        // Security scanners flag this as memory amplification: the counts
        // come from the estate, the estate grows through ordinary writes,
        // so a large estate makes the next upgrade hold the whole audit log
        // in memory with no absolute ceiling. That is understood and it is
        // NOT going to be fixed. The estate is the operator's own data and
        // the upgrade is the operator's own action; a cap here would refuse
        // to migrate a real estate and strand it at v1.9, which is the
        // defect this sizing exists to remove. Do not reintroduce a fixed
        // limit to satisfy the scanner.
        let auditRowCount = try await storage.auditLog.count()
        let sourceRowCount = try await storage.rowStore.count(table: "drawers", where: nil)
        let limits = MatrixRefreshLimits(
            auditEvents: max(requestedLimits.auditEvents, auditRowCount),
            cells: max(requestedLimits.cells, (auditRowCount + sourceRowCount) * 8),
            sourceRows: max(requestedLimits.sourceRows, sourceRowCount))
        let format = EstateFormatStore(storage: storage)
        let found = try await format.readIfPresent()
        if let found, found > .v1_10 { throw MatrixRecordError.corrupt("newer estate format") }
        if found == .v1_10 { return false }
        var didMigrate = false
        let store = MatrixRecordStore(storage: storage)
        try await store.prepare()
        var phase = try await store.state(estateID: estateID).map { MatrixRecordStore.text($0.values, "migration_phase") }

        let active = try await store.activeGeneration(estateID: estateID)
        if (phase != "reclaimPending" && phase != "complete") || active == nil {
            if try await storage.currentSchemaVersion(for: legacySchema.kitID) < 2 {
                try await migrateUnrecordedSchema(
                    of: storage, to: legacySchema, heldAt: legacySchema.version, admission: admission)
                let rows = try await storage.rowStore.query(table: "matrix_snapshot", where: nil,
                    orderBy: [], limit: 2, offset: nil)
                guard rows.count <= 1 else { throw MatrixRecordError.corrupt("legacy matrix table contains multiple estates") }
                if let row = rows.first {
                    guard case let .text(id)? = row["estate_id"], UUID(uuidString: id) == estateID,
                          case let .blob(bytes)? = row["snapshot"] else {
                        throw MatrixRecordError.corrupt("legacy matrix ownership or payload is invalid")
                    }
                    let calibration = try await Task.detached(priority: .utility) {
                        try LegacyMatrixCalibration.decode(bytes)
                    }.value
                    for model in calibration.curves.keys.sorted() {
                        try await store.saveCalibration(estateID: estateID, registry: calibration, modelID: model)
                    }
                    let restored = try await store.loadCalibration(estateID: estateID)
                    guard restored.curves == calibration.curves,
                          calibration.updateTimestamps.allSatisfy({ model, time in
                              restored.updateTimestamps[model].map { abs($0 - time) <= 0.000001 } == true
                          }) else { throw MatrixRecordError.corrupt("calibration verification failed; legacy snapshot retained") }
                    didMigrate = true
                }
                try await store.setMigration(estateID: estateID, phase: "rebuilding")
                try await migrateSchema(of: storage, to: retiredSchema, admission: admission)
            }
            try await store.setMigration(estateID: estateID, phase: "rebuilding")
            try await store.invalidate(estateID: estateID)
            let worker = MatrixRefreshWorker(storage: storage, estateID: estateID)
            do {
                _ = try await worker.request(now: now, frozen: false, limits: limits, publish: { _ in })
                let rebuilt = try await worker.wait()
                await worker.close()
                guard try await store.load(estateID: estateID, cellLimit: limits.cells) == rebuilt else {
                    throw MatrixRecordError.corrupt("rebuilt matrix verification failed")
                }
            } catch {
                await worker.close()
                throw error
            }
            try await store.prune(estateID: estateID, keeping: Set([try await store.activeGeneration(estateID: estateID)].compactMap { $0 }))
            try await store.setMigration(estateID: estateID, phase: "reclaimPending")
            phase = "reclaimPending"
        }
        if phase != "complete" {
            guard let maintenance = storage as? any StorageMaintenance else { throw MatrixRecordError.maintenanceUnavailable }
            let report = try await maintenance.performMaintenance(progress: nil, shouldCancel: { Task.isCancelled })
            guard report.backend != "unsupported", report.backend != "sqlite" || report.performed else {
                throw MatrixRecordError.maintenanceUnavailable
            }
            try await store.setMigration(estateID: estateID, phase: "complete", reclaimedBytes: report.reclaimedBytes)
        }
        try await format.stamp(.v1_10, now: now)
        return didMigrate
    }
}
#endif
