// DrawerStore+publishExtractedFacts.swift
//
// `publishExtractedFacts`: publish one drawer's extracted facts.
// `publishExtractedFacts` is one function of 174 lines with its doc comment; it stays whole
// under the small-files conversion's no-logic-change rule.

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
    /// Publish one completely processed source generation atomically. Nil means
    /// the source/recipe changed. A replay returns zero. Empty success never
    /// retires facts; absence from new model output is not a retraction. A
    /// fact whose id is already stored for the same claim refreshes an active
    /// machine row in place (`refreshStoredFact`) and leaves a withdrawn one
    /// alone; the return counts new rows only.
    public func publishExtractedFacts(
        sourceID: String, expectedContent: String, recipeID: String,
        facts: [KGFact], now: Date,
        derivation: FactDerivationPublicationContext? = nil,
        acceptDerivation: FactDerivationAcceptanceWriter? = nil
    ) async throws -> Int? {
        for fact in facts {
            try Self.validateNonEmpty(fact.subject, label: "subject")
            try Self.validateNonEmpty(fact.predicate, label: "predicate")
            try Self.validateNonEmpty(fact.object, label: "object")
            guard fact.sourceDrawerID.utf8.elementsEqual(sourceID.utf8), !fact.extractionSchemaVersion.isEmpty else {
                throw LocusKitError.invalidContent("extraction publication source mismatch")
            }
        }
        let stamp = try hlc.stamp(now: EpochMillis.from(now))
        let estateID = estateUuid
        let vocab = vocabulary
        return try await sourceTransaction(isolation: .serializable, now: now) { txn in
            guard let selected = try await LocusID.preferredRow(table: "drawers", id: sourceID,
                rows: txn.rowStore, columns: ["id"]) else { return nil }
            let sourcePredicate: StoragePredicate = .and([
                .eq(Column(table: "drawers", name: "id"), .text(Self.string(selected["id"]))), // id-binding: stored-row key
                .eq(Column(table: "drawers", name: "content"), .text(expectedContent)),
                Self.factExtractionSourcePredicate,
            ])
            guard let source = try await txn.rowStore.query(table: "drawers",
                where: sourcePredicate, orderBy: [], limit: 1, offset: nil).first else { return nil }
            let registry = try await txn.rowStore.query(table: "fact_extractor_models", where: .and([
                .eq(Column(table: "fact_extractor_models", name: "recipe_id"), .text(recipeID)),
                .bitmaskAll(Column(table: "fact_extractor_models", name: "is_active"),
                            mask: FactExtractorModelRow.activeFlag),
            ]), orderBy: [], limit: 1, offset: nil)
            guard !registry.isEmpty else { return nil }
            let op = Self.int64(source["operationalBitmap"])
            let sourceGuard = FactDerivationSourceGuard(sourceID: sourceID,
                content: Self.string(source["content"]), contentKind: ContentKind(rawValue: Int(BitField.extractField(
                    Self.int64(source["operationalBitmap"]), shift: 6, width: 6)))?.rawValue ?? ContentKind.prose.rawValue,
                adjectiveBitmap: Self.int64(source["adjectiveBitmap"]),
                provenance: Self.int64(source["provenance"]))
            if let derivation {
                guard let acceptDerivation,
                      sourceGuard.contentKind == derivation.expectedContentKind else { return nil }
                switch try await acceptDerivation(txn.rowStore, sourceGuard) {
                case .publish:
                    break
                case .retainExisting:
                    // A complete qualified result lost the deterministic
                    // selection. Settle this recipe's debt in the same guarded
                    // transaction, leaving its facts and accepted pointer alone.
                    if derivation.sourceComplete {
                        _ = try await txn.rowStore.update(table: "drawers",
                            values: ["operationalBitmap": .bitmap(op | DrawerFeatureFlags.factsExtracted.rawValue)],
                            where: sourcePredicate)
                    }
                    return 0
                case .refuse:
                    // Roll back any writes made by the acceptance callback.
                    throw LocusKitError.invalidContent("derivation acceptance refused")
                }
            } else if acceptDerivation != nil {
                throw LocusKitError.invalidContent("derivation writer requires context")
            }
            if op & DrawerFeatureFlags.factsExtracted.rawValue != 0 && derivation == nil { return 0 }
            let history = try await txn.rowStore.query(table: "kg_facts", where:
                .idEq(Column(table: "kg_facts", name: "sourceDrawerID"), sourceID)).filter { LocusID.key(Self.string($0["sourceDrawerID"])).utf8.elementsEqual(LocusID.key(sourceID).utf8) }
            if derivation != nil {
                // An id already stored must name the same claim as the fact and be
                // protocol-bound; anything else is an identity collision and the
                // whole publication is refused.
                for fact in facts {
                    if let existing = history.first(where: { Self.string($0["id"]) == fact.id }) {
                        let bound = try await txn.rowStore.query(table: "fact_derivation_bindings",
                            where: .eq(Column(table: "fact_derivation_bindings", name: "id"), .text(fact.id)),
                            orderBy: [], limit: 1, offset: nil)
                        guard !bound.isEmpty else {
                            throw LocusKitError.invalidContent("existing unbound fact identity collision")
                        }
                        guard Self.sameStoredClaim(existing, fact) else {
                            throw LocusKitError.invalidContent("derivation fact identity collision")
                        }
                    }
                }
            }
            var ids = Set(history.map { Self.string($0["id"]) })
            var seen = Set<String>()
            var filed = 0
            // The facts the publication binds to its result: every new row and
            // every refreshed or unchanged active row. A withdrawn row (state 18)
            // keeps its binding: it stays withdrawn and is never written.
            var bindable: [KGFact] = []
            let anchor = SubstrateTypes.LatticeAnchor.udcQid(
                Self.string(source["udcCode"]), qid: Self.string(source["wikidataQID"]))
            for fact in facts where seen.insert(fact.id).inserted {
                guard ids.insert(fact.id).inserted else {
                    // The id is stored: the identity refresh (LOCUSKIT_SPEC
                    // § FACT_EXTRACTION). Only an active-cluster machine row is
                    // refreshed; a withdrawn or otherwise retired row is left as it is.
                    guard let existing = history.first(where: { Self.string($0["id"]) == fact.id }),
                          Self.isRefreshableFactRow(existing) else { continue }
                    if derivation == nil, !Self.sameStoredClaim(existing, fact) { continue }
                    _ = try await Self.refreshStoredFact(existing, with: fact, resultID: derivation?.resultID,
                        canonical: derivation?.canonicalValues[fact.id], txn: txn, estateID: estateID,
                        vocabulary: vocab, stamp: stamp, anchor: anchor, actor: "fact-extraction-duty")
                    bindable.append(fact)
                    continue
                }
                // Inherit access policy, but a superseded SOURCE does not retire
                // its newly extracted claim. Source state is read when facts are
                // returned; the fact retains its own independent lifecycle.
                let values = Self.kgFactValues(fact.normalizedForSource(
                    adjectiveBitmap: Self.int64(source["adjectiveBitmap"]),
                    provenance: Self.int64(source["provenance"])))
                _ = try await txn.rowStore.insert(table: "kg_facts", values: values)
                if let canonical = derivation?.canonicalValues[fact.id] {
                    try await FactCanonicalValueStore.insert(canonical, factID: fact.id, rowStore: txn.rowStore)
                }
                filed += 1
                bindable.append(fact)
            }
            if let derivation {
                try await FactDerivationBindingStore.publish(context: derivation, facts: bindable,
                    source: sourceGuard, rowStore: txn.rowStore)
            }
            let desiredIDs = Set(facts.map(\.id))
            let inactiveIDs = Set(history.filter {
                !DeclaredStateRaws.isCurrentlyBelieved(Self.int64($0["adjectiveBitmap"]) & 63)
            }.map { Self.string($0["id"]) })
            // Only positively replaced duplicates are retired. An omitted fact,
            // even after a recipe change, remains an independently grounded claim.
            for row in history where !facts.isEmpty && !desiredIDs.contains(Self.string(row["id"])) {
                guard !Self.string(row["extractionSchemaVersion"]).isEmpty,
                      DeclaredStateRaws.isCurrentlyBelieved(Self.int64(row["adjectiveBitmap"]) & 63),
                      facts.contains(where: { !inactiveIDs.contains($0.id) && Self.replacesClaim($0, row) }) else { continue }
                let result = AuditGate.admit(estateUuid: estateID,
                    rowId: RowKeyDerivation.deterministicRowKey(from: Self.string(row["id"])),
                    nounType: .kgFact, verb: .retract,
                    prior: BitmapFields(adjective: UInt64(bitPattern: Self.int64(row["adjectiveBitmap"])),
                        operational: UInt64(bitPattern: Self.int64(row["operationalBitmap"])),
                        provenance: UInt64(bitPattern: Self.int64(row["provenanceBitmap"]))),
                    priorLatticeAnchor: anchor,
                    writes: [FieldWrite(slot: FieldSlot(column: .adjective, shift: 0, width: 6,
                        label: "state", legalValues: [0, 1, 2, 3, 16, 17, 18, 19, 32, 33]), value: 18)],
                    afterLatticeAnchor: anchor, vocabulary: vocab, hlc: stamp, actor: "fact-extraction-duty",
                    event: nil,
                    reason: "replaced by grounded extraction generation")
                let event: AuditEvent
                switch result {
                case .success(let admitted): event = admitted
                case .failure(let v): throw LocusKitError.invalidContent("fact replacement rejected by audit gate: \(v)")
                }
                // Bit 14 is set on the retired row for the same reason as in
                // `withdrawKGFact`: this retire cannot reach the vector store, so
                // it hands the fact to the span-encode duty's sweep, which
                // deletes its rows under every encoder lane and clears the bit.
                _ = try await txn.rowStore.update(table: "kg_facts",
                    values: ["adjectiveBitmap": .bitmap(event.afterBitmaps.adjective),
                             "operationalBitmap": .bitmap(Self.int64(row["operationalBitmap"]) | KGFact.factVectorsIndexedFlag)],
                    where: .eq(Column(table: "kg_facts", name: "id"), .text(Self.string(row["id"]))))
                try await txn.auditLog.append(event)
            }
            if derivation?.sourceComplete ?? true {
                _ = try await txn.rowStore.update(table: "drawers",
                    values: ["operationalBitmap": .bitmap(op | DrawerFeatureFlags.factsExtracted.rawValue)],
                    where: sourcePredicate)
            }
            return filed
        }
    }
}
