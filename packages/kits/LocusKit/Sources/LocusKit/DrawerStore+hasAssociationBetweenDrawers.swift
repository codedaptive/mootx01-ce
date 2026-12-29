// DrawerStore+hasAssociationBetweenDrawers.swift
//
// `hasAssociationBetweenDrawers`: True if any non-tombstoned association exists between the two
// drawer IDs in either direction.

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
    /// True if any non-tombstoned association exists between the two
    /// drawer IDs in either direction. Used by VectorSimilaritySignal to
    /// skip already-persisted pairs before emitting frames. This is an
    /// optimization that reduces churn; the DB-level INSERT-OR-IGNORE already
    /// guarantees correctness.
    public func hasAssociationBetweenDrawers(
        drawerIdA: String, drawerIdB: String
    ) async throws -> Bool {
        let table = "associations"
        let srcCol = Column(table: table, name: "sourceDrawerId")
        let tgtCol = Column(table: table, name: "targetDrawerId")
        let tombCol = Column(table: table, name: "tombstonedAt")
        let predicate = StoragePredicate.and([
            .or([
                .and([
                    .idEq(srcCol, drawerIdA),
                    .idEq(tgtCol, drawerIdB)
                ]),
                .and([
                    .idEq(srcCol, drawerIdB),
                    .idEq(tgtCol, drawerIdA)
                ])
            ]),
            .isNull(tombCol)
        ])
        let rows = try await storage.rowStore.query(table: table, where: predicate)
        return rows.contains { row in
            let source = LocusID.key(Self.string(row["sourceDrawerId"]))
            let target = LocusID.key(Self.string(row["targetDrawerId"]))
            let a = LocusID.key(drawerIdA), b = LocusID.key(drawerIdB)
            return (source.utf8.elementsEqual(a.utf8) && target.utf8.elementsEqual(b.utf8))
                || (source.utf8.elementsEqual(b.utf8) && target.utf8.elementsEqual(a.utf8))
        }
    }
}
