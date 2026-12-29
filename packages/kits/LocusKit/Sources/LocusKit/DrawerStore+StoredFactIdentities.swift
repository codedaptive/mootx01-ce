// DrawerStore+StoredFactIdentities.swift
//
// Carrying stored fact identities onto re-extracted facts.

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
    /// `facts` with each one's id replaced by the id of the stored machine fact
    /// it matches, for a re-extraction of `sourceID` (LOCUSKIT_SPEC
    /// § FACT_EXTRACTION, Identity refresh). Call it on the facts as they will
    /// be staged (after `normalizedForSource`) and before anything keyed by
    /// their ids is built or digested, so the derivation artifact carries the
    /// inherited ids and a replay of the same recipe stays a replay.
    ///
    /// A stored row matches when it is a machine fact (non-empty extraction
    /// schema) of this source bound to the same work key (`workKeyDigest`: the
    /// same task, semantic recipe, catalog, target policy and source revision,
    /// so a typed and an untyped result never take each other's rows), in the
    /// active cluster or withdrawn (raw 18), with the same source digest, subject,
    /// predicate, object and evidence quote. Assignment is one to one and
    /// deterministic: a fact whose own id is already stored for the source
    /// keeps it; every other fact, in id order, takes the best unclaimed match
    /// (active before withdrawn, then the same UTF-8 span, then the same
    /// template mask, then the lower id). A fact that takes an active row also
    /// takes its history fields (`KGFact.withInheritedIdentity(from:)`); one that
    /// takes a withdrawn row takes only the id, since publication leaves that
    /// row untouched. A fact with no match keeps its own id.
    public func inheritStoredFactIdentities(_ facts: [KGFact], sourceID: String,
                                            workKeyDigest: String) async throws -> [KGFact] {
        try Self.validateNonEmpty(sourceID, label: "sourceID")
        try Self.validateNonEmpty(workKeyDigest, label: "workKeyDigest")
        guard !facts.isEmpty else { return facts }
        let rows = try await storage.rowStore.query(table: "kg_facts",
            where: .idEq(Column(table: "kg_facts", name: "sourceDrawerID"), sourceID)).filter { LocusID.key(Self.string($0["sourceDrawerID"])).utf8.elementsEqual(LocusID.key(sourceID).utf8) }
        // Bindings by the source's own fact ids (the table is indexed by id,
        // not by work key), kept when they name this work key.
        var boundIDs = Set<String>()
        for row in rows where !Self.string(row["extractionSchemaVersion"]).isEmpty {
            let id = Self.string(row["id"])
            let binding = try await storage.rowStore.query(table: "fact_derivation_bindings",
                where: .eq(Column(table: "fact_derivation_bindings", name: "id"), .text(id)),
                orderBy: [], limit: 1, offset: nil).first
            if Self.string(binding?["work_key_digest"]) == workKeyDigest { boundIDs.insert(id) }
        }
        return Self.assignStoredFactIdentities(facts, storedRows: rows, boundIDs: boundIDs)
    }

    /// The assignment rule of `inheritStoredFactIdentities` over rows already
    /// read; `boundIDs` are the fact ids bound to the publication's work key.
    /// A stored row is matchable when its state is a declared cluster-A raw or
    /// withdrawn (18); every other raw, an undeclared one included, is not.
    static func assignStoredFactIdentities(_ facts: [KGFact], storedRows rows: [StorageRow],
                                           boundIDs: Set<String>) -> [KGFact] {
        let storedIDs = Set(rows.map { string($0["id"]) })
        var claimed = Set(facts.map(\.id).filter(storedIDs.contains))
        let withdrawn = Int64(RowState.withdrawn.rawValue)
        let matchable: [(fact: KGFact, active: Bool)] = rows.compactMap { row in
            let state = int64(row["adjectiveBitmap"]) & 63
            guard !string(row["extractionSchemaVersion"]).isEmpty, boundIDs.contains(string(row["id"])),
                  DeclaredStateRaws.isCurrentlyBelieved(state) || state == withdrawn,
                  let fact = try? kgFactFromRow(row) else { return nil }
            return (fact, state != withdrawn)
        }
        var inherited = facts
        let order = facts.indices.filter { !claimed.contains(facts[$0].id) }.sorted { facts[$0].id < facts[$1].id }
        for index in order {
            let candidate = facts[index]
            func rank(_ stored: (fact: KGFact, active: Bool)) -> (Int, Int, Int, String) {
                (stored.active ? 0 : 1,
                 stored.fact.evidenceStartUTF8Byte == candidate.evidenceStartUTF8Byte
                    && stored.fact.evidenceEndUTF8Byte == candidate.evidenceEndUTF8Byte ? 0 : 1,
                 stored.fact.templateBitmap == candidate.templateBitmap ? 0 : 1,
                 stored.fact.id)
            }
            let best = matchable.filter { stored in
                !claimed.contains(stored.fact.id)
                    && Self.sameText(LocusID.key(stored.fact.sourceDrawerID), LocusID.key(candidate.sourceDrawerID))
                    && Self.sameText(stored.fact.sourceDigest, candidate.sourceDigest)
                    && Self.sameText(stored.fact.subject, candidate.subject)
                    && Self.sameText(stored.fact.predicate, candidate.predicate)
                    && Self.sameText(stored.fact.object, candidate.object)
                    && Self.sameText(stored.fact.evidenceQuote, candidate.evidenceQuote)
            }.min { rank($0) < rank($1) }
            guard let best else { continue }
            claimed.insert(best.fact.id)
            inherited[index] = best.active ? candidate.withInheritedIdentity(from: best.fact) : candidate.withID(best.fact.id)
        }
        return inherited
    }
}
