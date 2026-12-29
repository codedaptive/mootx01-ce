import Foundation
import PersistenceKit
import PersistenceKitSQLite

public func repairAuditChronology(
    of storage: SQLiteStorage, admission: SchemaUpgradeAdmission?, now: Date
) async throws -> AuditChronologyRepairReport {
    _ = try requireSchemaUpgradeAdmission(admission)
    guard ISO8601.string(from: now) != "1970-01-01T00:00:00.000Z" else {
        throw StorageError.invalidConfiguration(reason: "audit chronology repair now must not format to the epoch sentinel")
    }
    let empty = AuditChronologyRepairReport(rowsRepaired: 0, rebuiltIndexes: [])
    guard try await storage.backend.storageLayoutVersion() < StorageLayoutLedger.version else { return empty }
    return try await storage.runAuditRepair { backend in
        try backend.repairAuditChronology(now: now)
    } ?? empty
}
