// DrawerFingerprintRefresh.swift
//
// The `mootx01 upgrade` pass that rewrites every stale drawer
// `content_fingerprint` once (LOCUSKIT_SPEC
// § FACT_SOURCE_REGRADE, Upgrade).
//
// Why a refresh: the fingerprint hashes the estate UUID and the drawer's
// lineage as text, in the uppercase `uuidString` form. A stored fingerprint
// hashed from another spelling, or from a lineage that was random when it was
// hashed (LOCUSKIT_SPEC, Unset lineage on decode), matches no recompute. Rows
// are treated alike whatever wrote them: the pass recomputes every drawer and
// writes only a fingerprint that differs, so a current row and a second run
// write nothing. The fingerprint is derived, not an access field, so no audit
// event is written. SQLite only; PostgreSQL is forward-only.

import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateTypes

/// The refresh's log: a count only, never a row id or content (drawer rows
/// that did not decode). Category per module convention.
private let drawerFingerprintRefreshLog = Logger(subsystem: MootProductIdentity.Logging.subsystem,
                                                 category: "LocusKit.DrawerFingerprintRefresh")

/// Rewrites every drawer `content_fingerprint` that is not the one its row
/// hashes to, once.
public enum DrawerFingerprintRefresh {
    public static func backfill(storage: any Storage) async throws -> Int {
        try await LocusKitSchema.openCurrent(storage)
        return try await storage.transaction(isolation: .serializable) { txn in
            let estate = try await FactSourceRegrade.estateIdentity(rows: txn.rowStore)
            let families = EstateFingerprintFamilies(estateUUID: estate.uuid.uuidString)
            let rows = try await txn.rowStore.query(table: "drawers", where: nil,
                orderBy: [OrderClause(column: Column(table: "drawers", name: "id"), direction: .ascending)],
                limit: nil, offset: nil)
            var rewritten = 0
            var undecodable = 0
            for row in rows {
                switch refreshedFingerprint(row, families: families) {
                case .current:
                    continue
                case .undecodable:
                    undecodable += 1
                case .stale(let fingerprint):
                    _ = try await txn.rowStore.update(table: "drawers",
                        values: ["content_fingerprint": .blob(fingerprint)],
                        where: .eq(Column(table: "drawers", name: "id"), .text(FactSourceRegrade.string(row["id"])))) // id-binding: stored-row key; row read by repair
                    rewritten += 1
                }
            }
            if undecodable > 0 {
                drawerFingerprintRefreshLog.warning(
                    "fingerprint refresh: \(undecodable, privacy: .public) drawer row(s) did not decode; their stored fingerprint was kept")
            }
            return rewritten
        }
    }

    /// What one drawer row needs.
    enum Refresh: Equatable {
        /// The stored fingerprint is the one the row hashes to.
        case current
        /// The row does not decode; its stored fingerprint is kept.
        case undecodable
        /// The fingerprint to store.
        case stale(Data)
    }

    /// The fingerprint to store for one drawer row.
    static func refreshedFingerprint(_ row: StorageRow, families: EstateFingerprintFamilies) -> Refresh {
        guard let drawer = try? DrawerStore.drawerFromRow(row) else { return .undecodable }
        let fingerprint = Data(families.fingerprint(of: drawer).toBytes())
        if case .blob(let stored)? = row["content_fingerprint"], stored == fingerprint { return .current }
        return .stale(fingerprint)
    }
}
