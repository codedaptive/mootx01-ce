// DrawerStore+allKGFactsIncludingRetired.swift
//
// `allKGFactsIncludingRetired`: All kg-facts estate-wide regardless of state — active AND retired
// (withdrawn, expired, decayed, superseded, rejected, tombstoned).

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
    /// All kg-facts estate-wide regardless of state — active AND retired
    /// (withdrawn, expired, decayed, superseded, rejected, tombstoned).
    ///
    /// This is the timeline read path: it returns the full lifecycle history
    /// of every fact ever filed, ordered by `filedAt` ascending so callers
    /// can trace how structured knowledge evolved over time.  Each returned
    /// `KGFact` carries its `adjectiveBitmap` intact; callers derive the
    /// lifecycle state via `(adjectiveBitmap & 0x3F)`, the raw RowState —
    /// the declared raws 0-3 (`DeclaredStateRaws.currentlyBelieved`) are
    /// Cluster-A active; every other raw is retired, an undeclared raw included,
    /// since it reads as `.rejected` (see `Adjectives.State`).
    ///
    /// Use `allKGFacts()` when you only need the currently-active set.
    /// Use this method only when you need the full history, e.g. to power
    /// `moot_fact_timeline`.
    ///
    /// Telemetry: emits `locuskit.kgfact.query_result_count`
    /// (tag: query="timeline") when monitoring is enabled.
    public func allKGFactsIncludingRetired() async throws -> [KGFact] {
        // No state-cluster predicate — return every row, all lifecycle states.
        let rows = try await storage.rowStore.query(
            table: "kg_facts",
            where: nil,
            orderBy: [OrderClause(column: Column(table: "kg_facts", name: "filedAt"), direction: .ascending)],
            limit: nil, offset: nil
        )
        let result = try await filterAcceptedFactDerivations(rows.map(Self.kgFactFromRow))
        // query="timeline" distinguishes this estate-wide all-history path
        // from the active-only "all" path in emitted telemetry.
        emitKGFactQuery(
            resultCount: result.count,
            estateTag: estateUuid.uuidString,
            queryLabel: "timeline"
        )
        return result
    }
}
