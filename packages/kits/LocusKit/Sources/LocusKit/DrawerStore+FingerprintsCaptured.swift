// DrawerStore+FingerprintsCaptured.swift
//
// Temporal reads: the fingerprints captured in a window.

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
    /// Returns the `Fingerprint256` of every non-tombstoned drawer whose
    /// event time falls in `window`, in ascending row-id order.
    ///
    /// Event time is the only clock (schema v23: `eventTime` NOT NULL). Feeds
    /// the MomentSummary OR-fold (substrate math §15.1 predicate π₁).
    ///
    /// - Parameter window: closed `[lower, upper]` Date range; both bounds
    ///   are inclusive.
    /// - Returns: fingerprints in ascending SQLite row-id order.
    public func fingerprintsCaptured(in window: ClosedRange<Date>) async throws -> [Fingerprint256] {
        let rows = try await storage.rowStore.query(
            table: "drawers",
            where: .and([
                Self.captureTimeInRangePredicate(lower: window.lowerBound, upper: window.upperBound),
                .isNull(Column(table: "drawers", name: "tombstonedAt"))
            ]),
            orderBy: [OrderClause(
                column: Column(table: "drawers", name: "id"),
                direction: .ascending
            )],
            limit: nil,
            offset: nil
        )
        // Read the persisted content_fingerprint column directly (a base-schema column, see
        // LocusKitSchema) rather than recomputing it per row. DrawerStore computes the
        // fingerprint once at insert and refreshes it at every update that can
        // change a fingerprint input (see `refreshContentFingerprint`), so this
        // read path is a column decode, not a recompute.
        return try rows.map { row in
            try Self.storedFingerprint(row, drawerId: Self.string(row["id"]))
        }
    }
}
