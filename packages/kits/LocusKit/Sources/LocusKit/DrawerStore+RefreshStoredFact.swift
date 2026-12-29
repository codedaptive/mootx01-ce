// DrawerStore+RefreshStoredFact.swift
//
// Refreshing one stored fact row, and the refresh reason.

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
    // ── Identity refresh (LOCUSKIT_SPEC § FACT_EXTRACTION, Identity refresh) ──
    //
    // A re-extraction that produces a claim already stored for the source keeps
    // the stored row: the new fact takes the stored id before its artifact is
    // digested (`inheritStoredFactIdentities`), and publication refreshes the
    // row in place (`refreshStoredFact`) with one audit entry.

    /// Refreshes one stored, refreshable machine fact in place from `fact`,
    /// inside the caller's transaction. Writes only the columns that differ
    /// among the refresh set: operational bits 0-12 and 16 (`KGFact.extractionAxesMask`:
    /// extractor class, assertion kind, specificity, confidence band, the judge), the
    /// extractor provider, model and version, the extraction schema version,
    /// the four evidence offsets, the search projection and its version and
    /// the template mask; plus the canonical value when `canonical` differs
    /// from the stored one. The id, the claim, the adjective and provenance
    /// bitmaps, `addedBy`, `filedAt`, operational bit 13, bit 14, bit 15 (the
    /// review state) and bits 17-62 are never written. The derivation marker
    /// and binding move with `FactDerivationBindingStore.publish`, which the
    /// caller runs.
    ///
    /// Any change, the move to `resultID` included, appends one audit event
    /// (verb mutate, no field writes, the prior operational bitmap masked to
    /// the extraction axes) whose reason names the old and new result, band
    /// and extractor, so the earlier values stay visible. A row with nothing
    /// to change gets no write and no event. Returns whether it wrote.
    @discardableResult
    static func refreshStoredFact(_ row: StorageRow, with fact: KGFact, resultID: String?,
        canonical: KGFactCanonicalValue?, txn: any StorageTransaction, estateID: UUID, vocabulary: Vocabulary,
        stamp: HLC, anchor: SubstrateTypes.LatticeAnchor, actor: String) async throws -> Bool {
        let id = string(row["id"])
        let storedOp = int64(row["operationalBitmap"])
        let mask = KGFact.extractionAxesMask
        let refreshedOp = (storedOp & ~mask) | (fact.operationalBitmap & mask)
        var values = refreshedTextColumns(row, with: fact)
        if refreshedOp != storedOp { values["operationalBitmap"] = .bitmap(refreshedOp) }
        for (column, value) in [("evidenceStart", Int64(fact.evidenceStart)),
                                ("evidenceEnd", Int64(fact.evidenceEnd)),
                                ("evidenceStartUTF8Byte", Int64(fact.evidenceStartUTF8Byte)),
                                ("evidenceEndUTF8Byte", Int64(fact.evidenceEndUTF8Byte))]
            where int64(row[column]) != value { values[column] = .int(value) }
        if int64(row["template_bitmap"]) != fact.templateBitmap { values["template_bitmap"] = .bitmap(fact.templateBitmap) }
        // A move to `resultID` is due when the marker or the binding names
        // another result: on a peer the two can arrive from different refresh
        // generations (each table syncs on its own, first arrival wins).
        var rebinds = false
        // The result the row moves from: the marker, or, when the marker
        // already names `resultID`, the stale binding being repaired.
        var previousResult = string(row["derivation_result_id"])
        if let resultID {
            let binding = try await txn.rowStore.query(table: "fact_derivation_bindings",
                where: .eq(Column(table: "fact_derivation_bindings", name: "id"), .text(id)),
                orderBy: [], limit: 1, offset: nil).first
            rebinds = previousResult != resultID || string(binding?["result_id"]) != resultID
            if previousResult == resultID { previousResult = string(binding?["result_id"]) }
        }
        var canonicalChanged = false
        if let canonical {
            let stored = try await FactCanonicalValueStore.values(factIDs: [id], rowStore: txn.rowStore)[id]
            canonicalChanged = !(stored.map { sameValue($0, canonical) } ?? false)
        }
        guard !values.isEmpty || rebinds || canonicalChanged else { return false }
        if !values.isEmpty {
            _ = try await txn.rowStore.update(table: "kg_facts", values: values,
                where: .eq(Column(table: "kg_facts", name: "id"), .text(id)))
        }
        if canonicalChanged, let canonical {
            // `insert` upserts on the fact id.
            try await FactCanonicalValueStore.insert(canonical, factID: id, rowStore: txn.rowStore)
        }
        let result = AuditGate.admit(estateUuid: estateID,
            rowId: RowKeyDerivation.deterministicRowKey(from: id), nounType: .kgFact, verb: .mutate,
            prior: BitmapFields(adjective: UInt64(bitPattern: int64(row["adjectiveBitmap"])),
                operational: UInt64(bitPattern: storedOp & mask),
                provenance: UInt64(bitPattern: int64(row["provenanceBitmap"]))),
            priorLatticeAnchor: anchor, writes: [], afterLatticeAnchor: anchor,
            vocabulary: vocabulary, hlc: stamp, actor: actor,
            event: nil,
            reason: refreshReason(row: row, fact: fact, storedOp: storedOp, refreshedOp: refreshedOp,
                                  previousResult: previousResult, resultID: resultID))
        let event: AuditEvent
        switch result {
        case .success(let admitted): event = admitted
        case .failure(let v): throw LocusKitError.invalidContent("\(Self.factRefreshGateRefusal): \(v)")
        }
        try await txn.auditLog.append(event)
        return true
    }

    /// The audit reason of a refresh, the same text in both ports (Rust
    /// `refresh_reason`): `refreshed by grounded extraction generation:
    /// result <old> -> <new>, confidence band <old> -> <new>, extractor <old>
    /// -> <new>`, where the old result is `previousResult` (the marker, or the
    /// stale binding a repair moves), a missing result reads `none`, the band
    /// is the raw 3-bit value of bits 10-12 and an extractor is provider, model,
    /// version and extraction schema joined by `|`.
    static func refreshReason(row: StorageRow, fact: KGFact, storedOp: Int64, refreshedOp: Int64,
                              previousResult storedResult: String, resultID: String?) -> String {
        let oldExtractor = [string(row["extractorProviderID"]), string(row["extractorModelID"]),
            string(row["extractorModelVersion"]), string(row["extractionSchemaVersion"])].joined(separator: "|")
        let newExtractor = [fact.extractorProviderID, fact.extractorModelID, fact.extractorModelVersion,
            fact.extractionSchemaVersion].joined(separator: "|")
        let oldBand = BitField.extractField(storedOp, shift: 10, width: 3)
        let newBand = BitField.extractField(refreshedOp, shift: 10, width: 3)
        return "refreshed by grounded extraction generation: result \(storedResult.isEmpty ? "none" : storedResult)"
            + " -> \(resultID ?? "none"), confidence band \(oldBand) -> \(newBand),"
            + " extractor \(oldExtractor) -> \(newExtractor)"
    }
}
