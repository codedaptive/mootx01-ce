// DrawerStore+countSpanIndexDebt.swift
//
// `countSpanIndexDebt`: Count of active, non-empty drawers whose bit 27 is clear — the span-encode
// drain's `pending`.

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
    /// Count of active, non-empty drawers whose bit 27 is clear — the
    /// span-encode drain's `pending`. A single `COUNT(*)` query
    /// (`RowStore.count(table:where:)`) answers it: this duty polls on a
    /// five-second cadence, so decoding every matching row just to measure
    /// `rows.count` would repeat the full materialization cost on every tick.
    /// The predicate goes in as `.literal`, so SQLite answers from
    /// `idx_drawers_span_debt_count` alone: with bound values it re-checks
    /// `content != ''` against every owed drawer's table row.
    public func countSpanIndexDebt() async throws -> Int {
        try await storage.rowStore.count(
            table: "drawers", where: .literal(Self.spanIndexDebtPredicate))
    }
}
