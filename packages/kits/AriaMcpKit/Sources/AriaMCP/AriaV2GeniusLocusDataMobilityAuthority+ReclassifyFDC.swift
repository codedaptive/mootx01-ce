// This file holds one function, `reclassifyFDC`, and is over 150 lines: its
// classify, ordered-apply, floor-stamp and reply phases share the scan
// counters, so splitting it would change its control flow.

import AriaMCPWire
import Foundation
import EideticLib
import GeniusLocusKit
import LatticeLib
import LocusKit
import PersistenceKit
import VaultKit
import ServingLib

extension AriaV2GeniusLocusDataMobilityAuthority {
    /// Full scan-and-apply reclassification. Phase A runs the expensive
    /// classify pass in parallel across active processors; Phase B applies
    /// repairs serially in scan order so the audit trail is deterministic.
    ///
    /// Apply repairs ONLY the primary udcCode + wikidataQID. udcFacets and
    /// wikidataQidsSecondary are carried forward unchanged — FDC re-lookup
    /// has no opinion on secondary classification, and a reclassify that
    /// wiped facets/secondary QIDs a human or the enrichment daemon attached
    /// would be a silent data loss. See contract §6.
    func reclassifyFDC(apply: Bool, mode: String, limit: Int?) async throws -> AriaV2DataMobilityOutcome {
        let fdcMode = mode == "all" ? FDCReclassifyMode.all : FDCReclassifyMode.suspectOnly
        let currentFDCDataVersion = FDC.dataVersion
        let currentFDCRecalculationVersion = FDC.recalculationVersion

        let priorFloor = try await kit.meta(in: handle, key: Self.fdcRecalcedDataVersionMetaKey)
        let drawers = try await kit.allDrawers(in: handle)
        let active = drawers.filter {
            // Dataset handles (contentKind == .dataset) carry structured JSON,
            // not classifiable free text. The FDC classifier must never reclassify
            // them — doing so would corrupt the DatasetHandleContent payload.
            // Locked decision: FDC classifier boundary.
            $0.tombstonedAt == nil && !$0.isKnewPast && !$0.isTerminal
                && $0.contentKind != .dataset
                && $0.adjectiveSensitivity.rawValue <= maximumSensitivity.rawValue
        }
        // Under a live grant a restricted or secret drawer is audited before it
        // is taken, and one whose audit fails is skipped, so the limit counts
        // served drawers and no drawer after it is audited.
        var gate = ReadUnderGrantReadGate(estateID: handle.estateUUID, grantID: grantID, live: grantLive)
        let scannedDrawers = await gate.admit(active, upTo: limit ?? active.count,
                                              write: ReadUnderGrantWriter(kit: kit, handle: handle, now: now).write)

        // Phase A — PARALLEL classify. Each drawer's content anchor is a pure
        // function of its content and stored kind over the pinned FDC artifacts:
        // the content-kind lookup never records, so it skips the shared-mutable
        // novel-token pool write, and every other artifact on the path is read-only after
        // init or lock-guarded. Results are indexed parallel to `scannedDrawers`
        // to preserve scan order for the serial audited write in Phase B.
        let anchors = await Self.classifyContentsInParallel(
            scannedDrawers.map {
                FDCReclassifyInput(
                    content: $0.content,
                    contentKind: $0.contentKind == .code ? .code : .text)
            })

        // Phase B — SERIAL, ORDERED apply. All counting, candidate selection,
        // example capture, and the audited `reanchorAnchor` write run in scan
        // order, so output (counters, ordered changes list, audit sequence) is
        // the same as a fully serial pass would produce.
        var scanned = 0
        var emptyContent = 0
        var unchanged = 0
        var candidateCount = 0
        var applied = 0
        var skippedNonCandidateChanges = 0
        var unclassifiedAfter = 0
        var examples: [FDCReclassifyChange] = []

        for (index, drawer) in scannedDrawers.enumerated() {
            scanned += 1
            if drawer.content.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                emptyContent += 1
            }

            let oldCode = Self.normalizedFDCCode(drawer.udcCode)
            let oldQID = Self.normalizedQID(drawer.wikidataQID)
            let anchor = anchors[index]
            let newCode = Self.normalizedFDCCode(anchor.code)
            let newQID = Self.normalizedQID(anchor.wikidataQID)

            if oldCode == newCode && oldQID == newQID {
                unchanged += 1
                continue
            }

            let candidate = Self.shouldRepairFDCAnchor(
                mode: fdcMode, oldCode: oldCode, oldQID: oldQID,
                newCode: newCode, newQID: newQID)
            guard candidate else {
                skippedNonCandidateChanges += 1
                continue
            }

            candidateCount += 1
            if newCode == Self.fdcSentinelCode { unclassifiedAfter += 1 }

            let change = FDCReclassifyChange(
                id: drawer.id, oldCode: oldCode, oldQID: oldQID,
                newCode: newCode, newQID: newQID)
            if examples.count < 25 { examples.append(change) }

            if apply {
                // Repair only the primary udcCode + wikidataQID that FDC re-lookup
                // produced. udcFacets and wikidataQidsSecondary are carried forward
                // from the existing drawer anchor — FDC re-lookup has no opinion on
                // secondary classification, so a reclassify apply must not silently
                // wipe facets/secondary QIDs a human or the enrichment daemon
                // already attached to the drawer. `changedBy: serverIdentity` attributes this
                // automated repair correctly in the audit trail.
                try await kit.reanchorAnchor(
                    handle,
                    rowID: drawer.id,
                    toLattice: LatticeAnchor(
                        udcCode: newCode,
                        udcFacets: drawer.udcFacets,
                        wikidataQID: newQID,
                        wikidataQidsSecondary: drawer.wikidataQidsSecondary),
                    changedBy: serverIdentity,
                    reason: "FDC reclassified via moot_reclassify_fdc",
                    now: now)
                applied += 1
            }
        }

        // Floor stamp: write estate-wide floor only on a complete full-mode
        // no-limit apply with no non-candidate changes left over. Every other
        // combination leaves the stored floor untouched. See contract §4.
        var floorAfter = priorFloor
        let floorStampStatus: String
        if apply && fdcMode == .all && limit == nil && skippedNonCandidateChanges == 0 {
            try await kit.stampFDCRecalculationFloor(
                handle,
                value: currentFDCRecalculationVersion)
            floorAfter = currentFDCRecalculationVersion
            floorStampStatus = "stamped"
        } else if !apply {
            floorStampStatus = "dry-run"
        } else if limit != nil {
            floorStampStatus = "skipped: limited run cannot update estate-wide floor"
        } else if fdcMode != .all {
            floorStampStatus = "skipped: mode=all is required for an estate-wide floor"
        } else {
            floorStampStatus = "skipped: changed non-suspect anchors remain"
        }

        // Build structured data (contract §3: 18 fields, 2 optional).
        let estateIDStr = AriaV2ArgumentDecoder.canonicalUUID(selectedEstateID)
        var data: [String: JSONValue] = [
            "applied": .bool(apply),
            "mode": .string(mode),
            "estate_id": .string(estateIDStr),
            "fdc_data_version": .string(currentFDCDataVersion),
            "fdc_recalculation_version": .string(currentFDCRecalculationVersion),
            "scanned": .integer(Int64(scanned)),
            "unchanged": .integer(Int64(unchanged)),
            "empty_content": .integer(Int64(emptyContent)),
            "candidates": .integer(Int64(candidateCount)),
            "updated": .integer(Int64(apply ? applied : 0)),
            "would_update": .integer(Int64(apply ? 0 : candidateCount)),
            "unclassified_after": .integer(Int64(unclassifiedAfter)),
            "skipped_non_candidate_changes": .integer(Int64(skippedNonCandidateChanges)),
            "floor_stamp": .string(floorStampStatus),
            "changes": .array(examples.map { change -> JSONValue in
                var entry: [String: JSONValue] = [
                    "id": .string(change.id),
                    "old_code": .string(change.oldCode),
                    "new_code": .string(change.newCode),
                ]
                if let oldQID = change.oldQID { entry["old_qid"] = .string(oldQID) }
                if let newQID = change.newQID { entry["new_qid"] = .string(newQID) }
                return .object(entry)
            }),
            "changes_omitted": .integer(Int64(max(0, candidateCount - examples.count))),
        ]
        // Optional fields: omit the key entirely when there is no value.
        if let before = priorFloor { data["estate_recalced_data_version_before"] = .string(before) }
        if let after = floorAfter { data["estate_recalced_data_version_after"] = .string(after) }

        return .init(data: .object(data))
    }
}
