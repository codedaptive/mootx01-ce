// DrawerStore+kgFacts.swift
//
// `kgFacts`: All facts from a source drawer in the RowState Cluster-A (active) set — the declared
// raws 0-3 (`DeclaredStateRaws.currentlyBelieved`) — ordered by filedAt ascending.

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
    /// All facts from a source drawer in the RowState Cluster-A (active)
    /// set — the declared raws 0-3 (`DeclaredStateRaws.currentlyBelieved`) —
    /// ordered by filedAt ascending. The generated column stores the raw 6-bit
    /// RowState, so the membership keeps active/pending/contested/accepted and
    /// drops every other raw, the retired B/C states and the undeclared raws
    /// alike; it reads the generated column, which carries its own index.
    ///
    /// Telemetry: emits `locuskit.kgfact.query_result_count`
    /// (tag: query="drawer") when monitoring is enabled.
    public func kgFacts(forDrawerID sourceDrawerID: String) async throws -> [KGFact] {
        let rows = try await storage.rowStore.query(
            table: "kg_facts",
            where: .and([
                .idEq(Column(table: "kg_facts", name: "sourceDrawerID"), sourceDrawerID),
                DeclaredStateRaws.membership(Column(table: "kg_facts", name: "g_state_cluster"),
                                             DeclaredStateRaws.currentlyBelieved)
            ]),
            orderBy: [OrderClause(column: Column(table: "kg_facts", name: "filedAt"), direction: .ascending)],
            limit: nil, offset: nil
        )
        let result = try await filterAcceptedFactDerivations(rows.filter { LocusID.key(Self.string($0["sourceDrawerID"])).utf8.elementsEqual(LocusID.key(sourceDrawerID).utf8) }.map(Self.kgFactFromRow))
        // query="drawer" labels the per-drawer KGFact query path.
        emitKGFactQuery(
            resultCount: result.count,
            estateTag: estateUuid.uuidString,
            queryLabel: "drawer"
        )
        return result
    }

    /// Active kg-facts with optional subject and/or sourceDrawerID equality filters
    /// pushed into SQL.
    ///
    /// When `subjectEq` or `sourceDrawerIDEq` are non-nil their equality predicates
    /// are compiled into the SQL WHERE clause alongside the active-cluster guard
    /// (`g_state_cluster` in the declared cluster-A raws 0-3). This lets the engine use `idx_kg_facts_subject`
    /// and `idx_kg_facts_sourceDrawer` rather than loading the whole table and
    /// filtering in Swift. When both are nil the query is equivalent to `allKGFacts`.
    ///
    /// Callers that need only the `g_state_cluster` guard should use `allKGFacts`
    /// directly; this method is for fact-search paths that carry exact-match filters.
    public func kgFacts(subjectEq: String? = nil, sourceDrawerIDEq: String? = nil) async throws -> [KGFact] {
        // Build the predicate list. The active-cluster guard is always present;
        // equality terms are added only when the caller supplies a value.
        var predicates: [StoragePredicate] = [
            DeclaredStateRaws.membership(Column(table: "kg_facts", name: "g_state_cluster"),
                                         DeclaredStateRaws.currentlyBelieved),
        ]
        if let subject = subjectEq {
            // idx_kg_facts_subject covers this column.
            predicates.append(.eq(Column(table: "kg_facts", name: "subject"), .text(subject)))
        }
        if let sourceID = sourceDrawerIDEq {
            // idx_kg_facts_sourceDrawer covers this column.
            predicates.append(.idEq(Column(table: "kg_facts", name: "sourceDrawerID"), sourceID))
        }
        let rows = try await storage.rowStore.query(
            table: "kg_facts",
            where: .and(predicates),
            orderBy: [OrderClause(column: Column(table: "kg_facts", name: "filedAt"), direction: .ascending)],
            limit: nil, offset: nil
        )
        let result = try await filterAcceptedFactDerivations(rows.filter { row in sourceDrawerIDEq.map { id in LocusID.key(Self.string(row["sourceDrawerID"])).utf8.elementsEqual(LocusID.key(id).utf8) } ?? true }.map(Self.kgFactFromRow))
        emitKGFactQuery(
            resultCount: result.count,
            estateTag: estateUuid.uuidString,
            queryLabel: "filtered"
        )
        return result
    }
}
