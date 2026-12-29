// DrawerStore+RefreshTransferredFacts.swift
//
// `refreshTransferredFacts`.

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
    /// Applies an accepted transferred fact result to the rows this device
    /// already holds (CONVERGENCEKIT_SPEC I-14: a refresh syncs as a new
    /// audited version). `kg_facts`, bindings and canonical values sync
    /// append-only, so a peer's in-place refresh of a fact never arrives here;
    /// the new result and its artifact do. Inside one serializable transaction
    /// the derivation receiver's `acceptDerivation` re-checks and commits the
    /// result against the source row; on `.publish` every artifact fact whose
    /// marker or binding names another result is refreshed exactly as
    /// publication refreshes it (`refreshStoredFact`, actor `derivation-receiver`)
    /// and rebound, a withdrawn row is left as it is, and a row whose marker and
    /// binding both name this result (it arrived by sync) is unchanged.
    /// `.retainExisting` writes nothing and returns 0; `.refuse` rolls back. A
    /// fact whose stored row is missing or names another claim refuses the whole
    /// transaction. Returns nil when the source row is gone, else the number of
    /// rows refreshed.
    public func refreshTransferredFacts(sourceID: String, facts: [KGFact],
        context: FactDerivationPublicationContext, now: Date,
        acceptDerivation: FactDerivationAcceptanceWriter) async throws -> Int? {
        try Self.validateNonEmpty(sourceID, label: "sourceID")
        guard facts.allSatisfy({ $0.sourceDrawerID.utf8.elementsEqual(sourceID.utf8) }) else {
            throw LocusKitError.invalidContent("transferred fact source mismatch")
        }
        let stamp = try hlc.stamp(now: EpochMillis.from(now))
        let estateID = estateUuid
        let vocab = vocabulary
        return try await sourceTransaction(isolation: .serializable, now: now) { txn in
            guard let source = try await LocusID.preferredRow(table: "drawers", id: sourceID, rows: txn.rowStore) else { return nil }
            let sourceGuard = FactDerivationSourceGuard(sourceID: sourceID,
                content: Self.string(source["content"]), contentKind: ContentKind(rawValue: Int(BitField.extractField(
                    Self.int64(source["operationalBitmap"]), shift: 6, width: 6)))?.rawValue ?? ContentKind.prose.rawValue,
                adjectiveBitmap: Self.int64(source["adjectiveBitmap"]),
                provenance: Self.int64(source["provenance"]))
            switch try await acceptDerivation(txn.rowStore, sourceGuard) {
            case .publish: break
            case .retainExisting: return 0
            case .refuse: throw LocusKitError.invalidContent("derivation acceptance refused")
            }
            let anchor = SubstrateTypes.LatticeAnchor.udcQid(
                Self.string(source["udcCode"]), qid: Self.string(source["wikidataQID"]))
            var seen = Set<String>()
            var refreshed: [KGFact] = []
            for fact in facts where seen.insert(fact.id).inserted {
                guard let row = try await txn.rowStore.query(table: "kg_facts",
                    where: .eq(Column(table: "kg_facts", name: "id"), .text(fact.id)),
                    orderBy: [], limit: 1, offset: nil).first, Self.sameStoredClaim(row, fact) else {
                    throw LocusKitError.invalidContent("transferred fact identity collision")
                }
                guard Self.isRefreshableFactRow(row) else { continue }
                let binding = try await txn.rowStore.query(table: "fact_derivation_bindings",
                    where: .eq(Column(table: "fact_derivation_bindings", name: "id"), .text(fact.id)),
                    orderBy: [], limit: 1, offset: nil).first
                // A row of another work key is never taken over.
                guard Self.string(binding?["work_key_digest"]) == context.workKeyDigest else {
                    throw LocusKitError.invalidContent("transferred fact bound to another work key")
                }
                // Already applied only when the marker and the binding both name
                // this result; either one naming another is repaired here.
                if Self.string(row["derivation_result_id"]) == context.resultID,
                   Self.string(binding?["result_id"]) == context.resultID { continue }
                try await Self.refreshStoredFact(row, with: fact, resultID: context.resultID,
                    canonical: context.canonicalValues[fact.id], txn: txn, estateID: estateID,
                    vocabulary: vocab, stamp: stamp, anchor: anchor, actor: "derivation-receiver")
                refreshed.append(fact)
            }
            try await FactDerivationBindingStore.publish(context: context, facts: refreshed,
                source: sourceGuard, rowStore: txn.rowStore)
            return refreshed.count
        }
    }
}
