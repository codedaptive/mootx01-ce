// VaultClassMarker.swift
//
// The vault-class mark on drawers captured by vault import (rulings J2 A and
// V1 A): LocusKit `DrawerFeatureFlags.isVaultClass`, operational bit 30. The
// Jev judge's sensitivity gate reads it and keeps a vault-class drawer's text
// on the device.
//
// `DrawerMapping.makeCaptureFrame` sets the bit on every frame a vault import
// builds. Drawers imported before that carry no bit-30 mark, so `mootx01
// upgrade` runs `backfill(storage:)` once per estate. A drawer is marked when
// it matches LocusKit's vault-import rule (`VaultImportRule.matches`: channel
// `importedFile`, `addedBy` not the JSON or palace importer's fixed actor),
// the same function the Jev gate and the inbound sync seam read. A re-import
// of an unchanged note writes nothing, so this step is what marks those
// drawers. The rule errs toward marking: drawers filed over MCP with no channel
// argument, stamped `importedFile`, are marked too, so their text never reaches
// the cloud judge.
//
// The step sets bit 30 and writes no other bit. Bit 18 (the reserved locked
// zone, SPEC_LOCKED_ZONE) is untouched by this and every other upgrade step
// (ruling R2 A).
//
// Projected read, then one update per row with the literal new bitmap (the row
// store has no bitwise UPDATE), in one transaction; a second run finds no row
// to change. SQLite estates only: PostgreSQL is forward-only, so the upgrade
// step skips it.

import Foundation
import LocusKit
import PersistenceKit

/// The vault-class step for drawers imported before vault import marked them
/// with bit 30.
public enum VaultClassMarker {

    /// Every drawer in `storage` that matches LocusKit's vault-import rule
    /// (`VaultImportRule.matches`) gains the vault-class bit 30; no other bit
    /// changes. Returns how many drawers changed; 0 on a second run.
    public static func backfill(storage: any Storage) async throws -> Int {
        let vaultClass = DrawerFeatureFlags.isVaultClass.rawValue
        do {
            try await LocusKitSchema.openCurrent(storage)
        } catch let error as LocusKitError {
            throw storageError(error)
        }
        return try await storage.transaction(isolation: .serializable) { transaction in
            let rows = try await transaction.rowStore.query(
                table: "drawers", where: nil, orderBy: [], limit: nil, offset: nil,
                columns: ["id", "addedBy", "operationalBitmap"])
            var marked = 0
            for row in rows {
                guard case let .text(id)? = row["id"], case let .text(addedBy)? = row["addedBy"] else { continue }
                let current: Int64
                switch row["operationalBitmap"] {
                case .int(let value)?, .bitmap(let value)?: current = value
                default: continue
                }
                guard VaultImportRule.matches(operationalBitmap: current, addedBy: addedBy),
                      current & vaultClass == 0 else { continue }
                marked += try await transaction.rowStore.update(
                    table: "drawers",
                    values: ["operationalBitmap": .bitmap(current | vaultClass)],
                    where: .eq(Column(table: "drawers", name: "id"), .text(id)))
            }
            return marked
        }
    }

    private static func storageError(_ error: LocusKitError) -> StorageError {
        switch error {
        case .migrationRequired(let stored, let required):
            .frozenSchemaRequiresMigration(
                kitID: LocusKitSchema.kitID, storedVersion: stored, declaredVersion: required)
        default:
            .backendError(underlying: error.description)
        }
    }
}
