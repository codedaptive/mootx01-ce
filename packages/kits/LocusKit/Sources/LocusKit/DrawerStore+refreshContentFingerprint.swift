// DrawerStore+refreshContentFingerprint.swift
//
// `refreshContentFingerprint`: recompute a drawer's stored fingerprint in the caller's transaction.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Recomputes `content_fingerprint` for one drawer row and writes it
    /// back, inside the caller's open transaction.
    ///
    /// Called after every write to the `drawers` table that can change a
    /// fingerprint input — `adjectiveBitmap`, `operationalBitmap`,
    /// `provenance`, `udcCode`, `wikidataQID`, `lineageID`, `eventTime`
    /// (see `EstateFingerprintFamilies.fingerprint(of:)`) — so the stored
    /// column never drifts from the row it summarizes. Deliberately called
    /// unconditionally after *every* `drawers` UPDATE in `DrawerStore`, even
    /// ones that only touch non-fingerprint columns (e.g. `content`,
    /// `tombstonedAt`): a blanket rule ("always refresh after a drawers
    /// write") is one invariant to verify, versus a per-site "does this
    /// particular update touch a fingerprint input" judgment call that a
    /// future call site could get wrong. The added cost is one row re-read
    /// plus one cheap hash-family recompute (substrate math, not I/O-bound)
    /// — negligible next to the write path's existing gate/audit-log work,
    /// and it happens once per write, never on the `fingerprintsCaptured`/
    /// `fingerprintBitSeries` read path that this column exists to spare: that
    /// path reads the stored value and never recomputes it.
    ///
    /// No-ops silently if the row is gone (e.g. concurrent tombstone-and-
    /// erase raced ahead of this refresh) — nothing to refresh.
    func refreshContentFingerprint(
        drawerId: String,
        txn: any StorageTransaction
    ) async throws {
        let row = try await LocusID.preferredRow(table: "drawers", id: drawerId, rows: txn.rowStore)
        guard let row else { return }
        let drawer = try Self.drawerFromRow(row)
        let families = EstateFingerprintFamilies(estateUUID: estateUuid.uuidString)
        let fingerprint = families.fingerprint(of: drawer)
        _ = try await txn.rowStore.update(
            table: "drawers",
            values: ["content_fingerprint": .blob(Data(fingerprint.toBytes()))],
            where: .eq(Column(table: "drawers", name: "id"), .text(Self.string(row["id"]))) // id-binding: stored-row key
        )
    }
}
