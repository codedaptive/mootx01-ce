// DrawerStore+countStatusKGFacts.swift
//
// `countStatusKGFacts`: The kg-fact count an estate status reports (`KGFactStatusCounts`): the
// number `allKGFacts()` would return.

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
    /// The kg-fact count an estate status reports (`KGFactStatusCounts`):
    /// the number `allKGFacts()` would return. One COUNT query over the
    /// active facts; then, on an estate carrying
    /// the derivation protocol, only the facts with a derivation marker or a
    /// binding row are read and put through `filterAcceptedFactDerivations`,
    /// and the ones it drops are subtracted.
    public func countStatusKGFacts() async throws -> KGFactStatusCounts {
        let acceptanceSource = factDerivationAcceptanceSource
        let activeFacts: StoragePredicate = DeclaredStateRaws.membership(
            Column(table: "kg_facts", name: "g_state_cluster"), DeclaredStateRaws.currentlyBelieved)
        let active = try await storage.rowStore.count(table: "kg_facts", where: activeFacts)
        guard try await FactDerivationBindingStore.hasProtocolSchema(
            storage: storage, acceptanceSource: acceptanceSource) else {
            return KGFactStatusCounts(active: active)
        }
        // The facts acceptance can drop: those marked with a derivation
        // result, and those a binding row names. Every other active fact is
        // kept by `filterAcceptedFactDerivations` unread.
        var candidateIDs = Set<String>()
        for row in try await storage.rowStore.query(
            table: "kg_facts",
            where: .and([activeFacts, .isNotNull(Column(table: "kg_facts", name: "derivation_result_id"))]),
            orderBy: [], limit: nil, offset: nil) {
            if case .text(let id)? = row["id"] { candidateIDs.insert(id) }
        }
        for row in try await storage.rowStore.query(
            table: "fact_derivation_bindings", where: nil, orderBy: [], limit: nil, offset: nil) {
            if case .text(let id)? = row["id"] { candidateIDs.insert(id) }
        }
        guard !candidateIDs.isEmpty else { return KGFactStatusCounts(active: active) }
        // Read the active candidates in bounded `IN` batches, ordered so the
        // reads are deterministic.
        var candidates: [KGFact] = []
        let ordered = candidateIDs.sorted()
        for start in stride(from: 0, to: ordered.count, by: 512) {
            let batch = ordered[start..<min(start + 512, ordered.count)].map { TypedValue.text($0) }
            let rows = try await storage.rowStore.query(
                table: "kg_facts",
                where: .and([activeFacts, .in(Column(table: "kg_facts", name: "id"), batch)]),
                orderBy: [], limit: nil, offset: nil)
            candidates += try rows.map(Self.kgFactFromRow)
        }
        let kept = Set(try await filterAcceptedFactDerivations(
            candidates, acceptanceSource: acceptanceSource).map(\.id))
        return KGFactStatusCounts(active: active - candidates.filter { !kept.contains($0.id) }.count)
    }
}
