// LocusErasureLedger.swift
//
// LocusKit's write to PersistenceKit's grow-only erasure ledger, matched by
// every spelling of the drawer id.

import PersistenceKit
import SubstrateTypes

/// LocusKit's erasure-ledger write.
enum LocusErasureLedger {

    /// Records `drawerId` in the erasure ledger at `erasedHlc` unless the
    /// append-only ledger already holds it in any spelling (LOCUSKIT_SPEC
    /// § ID binding). The ledger can hold the drawer under its other spelling:
    /// a peer's erase is recorded as sent, and an expunge walks both physical
    /// copies of one UUID. It reads first rather than catching a duplicate
    /// key, because a failed statement aborts a PostgreSQL transaction. The
    /// Rust twin is `record_erasure` (rust/src/record_erasure.rs).
    static func recordErasure(rowStore: any RowStore, drawerId: String, erasedHlc: HLC) async throws {
        let held = try await rowStore.query(
            table: ErasureLedgerTables.ledger,
            where: .idEq(Column(table: ErasureLedgerTables.ledger, name: "drawer_id"), drawerId),
            orderBy: [],
            limit: 1,
            offset: nil
        )
        guard held.isEmpty else { return }
        try await ErasureLedgerOps.recordErasure(rowStore: rowStore, drawerId: drawerId, erasedHlc: erasedHlc)
    }
}
