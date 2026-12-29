import Foundation
import GeniusLocusKit
import LocusKit

// PalaceBridge.importKGTriple, the guarded import of one KG triple as KGFacts.
extension PalaceBridge {

    // MARK: - KG triple import

    /// Import one KG triple as a `KGFact`. Temporal validity (valid_from, valid_to,
    /// confidence) is encoded as additional KGFacts with predicates
    /// `"temporal:valid_from"`, `"temporal:valid_to"`, and `"temporal:confidence"`,
    /// anchored to the triple id. `fdcUnclassified` in the report is incremented once
    /// per call regardless of auxiliary temporal facts.
    ///
    /// ## Import guards
    ///
    /// **Foreign-anchor rejection:** A KG fact whose `sourceDrawerID` does not
    /// correspond to a believed drawer lineage in the estate is rejected, so a fact
    /// from a foreign palace cannot create a dangling reference. The anchor is
    /// resolved via `DrawerMapping.lineageID(forStableSourceKey:)` and checked
    /// against `existingLineageIDs`, the set captured AFTER the chroma and entity
    /// passes, so triples referencing drawers imported in the same `importPalace`
    /// call are accepted.
    ///
    /// **Re-import dedup:** Each fact is identified by its signature over subject,
    /// predicate, object and the palace key (`sourceDrawerID`, `""` when none), built
    /// by `kgTripleSignature`; that key is the anchor stored and inserted. The encoding
    /// is length-prefixed and `existingKGSignatures` holds its UTF-8 bytes, so a fact
    /// matches only when every part is byte-equal. If its signature is already present
    /// in `existingKGSignatures` the fact is skipped. No-key triples with equal
    /// subject, predicate and object are one claim. Each written signature is added at
    /// once, so a batch also avoids within-batch duplicates. A no-key triple is also
    /// looked up by its id in the `legacyKGSignatures` snapshot (old Rust filed the
    /// triple id in `sourceDrawerID`), never inserted there. Known edge: a pre-KH keyed
    /// row (empty foreign key, `sourceDrawerID` = palace key) is in that snapshot, so a
    /// no-key triple whose id equals that key with equal s/p/o matches it.
    func importKGTriple(
        id: String,
        subject: String,
        predicate: String,
        object: String,
        validFrom: String?,
        validTo: String?,
        confidenceText: String?,
        sourceDrawerID: String,
        handle: EstateHandle,
        existingLineageIDs: Set<UUID>,
        tombstonedLineageIDs: Set<UUID>,
        existingKGSignatures: inout Set<[UInt8]>,
        legacyKGSignatures: Set<[UInt8]>,
        now: Date,
        report: inout ImportReport
    ) async throws {
        // Reject facts whose source anchor does not exist in the estate. An empty
        // sourceDrawerID is allowed (estate-level facts have no anchor).
        if !sourceDrawerID.isEmpty {
            let srcLineage = DrawerMapping.lineageID(forStableSourceKey: sourceDrawerID)
            // Tombstone guard: lineage was withdrawn/erased, so the anchor is gone.
            if tombstonedLineageIDs.contains(srcLineage) {
                report.itemsSkipped += 1
                return
            }
            // Foreign-anchor guard: the anchor must be a currently-believed drawer in
            // this estate. Tombstoned lineages are excluded above; this covers a
            // lineage that was never imported at all.
            if !existingLineageIDs.contains(srcLineage) {
                report.itemsSkipped += 1
                return
            }
        }

        // Skip re-imported facts that are content-identical to an already-present fact.
        let sig = Array(Self.kgTripleSignature(
            subject: subject, predicate: predicate, object: object, anchor: sourceDrawerID).utf8)
        if existingKGSignatures.contains(sig) {
            // Duplicate detected — do not create a second active KGFact.
            report.itemsSkipped += 1
            return
        }
        if Self.matchesLegacyTripleID(
            subject: subject, predicate: predicate, object: object, tripleID: id,
            sourceKey: sourceDrawerID, legacyKGSignatures: legacyKGSignatures
        ) {
            report.itemsSkipped += 1
            return
        }

        // sourceDrawerID is left empty: the palace key names a drawer in the
        // *foreign* estate and resolves to nothing local, so it belongs in
        // foreignSourceKey. The triple's own id goes to foreignRecordID.
        _ = try await kit.captureKGFact(
            handle,
            subject: subject,
            predicate: predicate,
            object: object,
            sourceDrawerID: "",
            foreignSourceKey: sourceDrawerID,
            foreignRecordID: id,
            now: now
        )
        // Register this signature so within-batch duplicates are also caught.
        existingKGSignatures.insert(sig)
        report.fdcUnclassified += 1

        // Additional KGFacts for temporal validity fields that KGFact itself
        // has no stored columns for.
        if let vf = validFrom, !vf.isEmpty {
            _ = try await kit.captureKGFact(
                handle,
                subject: id,
                predicate: "temporal:valid_from",
                object: vf,
                sourceDrawerID: "",
                foreignSourceKey: sourceDrawerID,
                foreignRecordID: id,
                now: now
            )
        }
        if let vt = validTo, !vt.isEmpty {
            _ = try await kit.captureKGFact(
                handle,
                subject: id,
                predicate: "temporal:valid_to",
                object: vt,
                sourceDrawerID: "",
                foreignSourceKey: sourceDrawerID,
                foreignRecordID: id,
                now: now
            )
        }
        if let conf = confidenceText.flatMap(Double.init) {
            _ = try await kit.captureKGFact(
                handle,
                subject: id,
                predicate: "temporal:confidence",
                object: String(conf),
                sourceDrawerID: "",
                foreignSourceKey: sourceDrawerID,
                foreignRecordID: id,
                now: now
            )
        }
    }
}
