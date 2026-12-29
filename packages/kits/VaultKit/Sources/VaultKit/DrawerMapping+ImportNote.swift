import Foundation
import GeniusLocusKit
import LocusKit

// DrawerMapping.importNote, the per-item import of one note through the capture seam.
// Over 150 lines: importNote is one 195-line function, and splitting it needs an extracted helper (a logic edit).
extension DrawerMapping {

    // MARK: - Per-item import

    /// Import one note: build a `CaptureFrame`, capture the drawer through
    /// the GLK verb surface, then create the note's `.references` tunnels
    /// (de-duplicated against `existingTunnelSignatures` so a re-import
    /// adds no duplicates).
    ///
    /// ## Content-idempotent matching
    ///
    /// When a note's lineage matches an active drawer, the flattened content is
    /// byte-identical, and no sensitivity upgrade is requested, the import is a
    /// no-op: no supersession, no UUID rotation. Content is compared against
    /// `existingContentByLineage[lineage]`, which the caller builds from the
    /// active-drawer snapshot taken before the loop. A sensitivity upgrade
    /// (incoming tier strictly higher than stored) bypasses the guard, so the
    /// tier raise lands even when content is unchanged.
    ///
    /// ## Tombstone-aware matching
    ///
    /// When a note's lineage appears in `tombstonedLineageIDs` (it was erased or
    /// withdrawn), the note is not resurrected. The outcome is `.skippedTombstoned`,
    /// counted in `ImportReport.drawersSkippedTombstoned`.
    ///
    /// ## Sensitivity floor
    ///
    /// `existingSensitivityByLineage` carries the current tier of every
    /// believed drawer (across ALL tiers) so the sensitivity FLOOR can be
    /// enforced: a re-import may RAISE a drawer's tier but never LOWER it.
    /// This closes the supersession-downgrade attack.
    public func importNote(
        _ note: NoteIR,
        kit: GeniusLocusKit,
        handle: EstateHandle,
        existingLineageIDs: Set<UUID>,
        existingSensitivityByLineage: [UUID: AdjectiveSensitivity],
        tombstonedLineageIDs: Set<UUID>,
        existingContentByLineage: [UUID: String],
        existingStableSourceKeyByLineage: [UUID: String] = [:],
        existingTunnelSignatures: inout Set<[UInt8]>,
        now: Date
    ) async throws -> ImportOutcome {
        let content = note.flattenedBody
        // I-5: empty content cannot be captured. Skip rather than emit a
        // frame the substrate will reject.
        guard !content.isEmpty else {
            return .skipped(reason: "empty content (I-5: content must be non-empty)")
        }

        var (frame, classified) = makeCaptureFrame(for: note, content: content)

        // Security: moot_id lineage-hijack guard. Mirrors the path-identity
        // discriminator in buildNoteFrame — see that function for the full
        // rationale and the guard's boundary. Fires when (1) the claimed UUID
        // targets an existing lineage, (2) the note's vault path is FOREIGN to
        // the claimed lineage (path does not match the export path recorded for
        // that lineage; FNV fallback when no export path is recorded), AND
        // (3) the incoming body differs from what the estate has for that
        // lineage. Condition 3 permits sensitivity-only upgrades on unchanged
        // content.
        let fnvLineage = Self.lineageID(forStableSourceKey: note.stableSourceKey)
        if let claimedID = frame.lineageID,
           existingLineageIDs.contains(claimedID),
           existingContentByLineage[claimedID] != content {
            let isPathForeign: Bool
            if let recordedKey = existingStableSourceKeyByLineage[claimedID] {
                isPathForeign = recordedKey != note.stableSourceKey
            } else {
                isPathForeign = claimedID != fnvLineage
            }
            if isPathForeign {
                frame.lineageID = fnvLineage
            }
        }

        let lineage = frame.lineageID ?? fnvLineage

        // Tombstoned lineages are never resurrected. The check runs before the
        // active-lineage check so a lineage erased between runs cannot fall through
        // to supersession.
        if tombstonedLineageIDs.contains(lineage) {
            return .skippedTombstoned
        }

        let isUpdate = existingLineageIDs.contains(lineage)

        // Content-idempotent: an active drawer with byte-identical content and no
        // sensitivity upgrade is skipped, with no supersession and no UUID rotation.
        // Supersession runs only when content or tier changed.
        //
        // An upgrade must proceed even with an identical body (e.g. a note re-tagged
        // `sensitivity: secret` after capture as `.normal`). A lower incoming tier is
        // not an upgrade; the floor below holds the stored tier.
        let requestedSensitivity = frame.sensitivity
        let existingTier = existingSensitivityByLineage[lineage]
        // Upgrade = incoming tier strictly above stored (rawValue: normal 0, elevated 16,
        // restricted 32, secret 48).
        let isSensitivityUpgrade = existingTier.map { requestedSensitivity.rawValue > $0.rawValue } ?? false
        if isUpdate, let existingContent = existingContentByLineage[lineage],
           existingContent == content, !isSensitivityUpgrade {
            return .skippedUnchanged
        }

        // Floor: a re-import never lowers an existing drawer's tier (numeric max over rawValue).
        if let existingTier = existingSensitivityByLineage[lineage],
           existingTier.rawValue > frame.sensitivity.rawValue {
            frame.sensitivity = existingTier
        }

        // `.regular` enqueues the drawer for the Corpus drain to write the BM25
        // and vector lanes, returning without waiting for semantic encoding.
        // Use the import's write instant for the enqueue HLC, not the note's event time.
        //
        // Classify only the typed `VerbError.disciplineViolation`. A refusal on
        // a new lineage is a plain skip. On an update, the supersession cascade
        // rolls back the successor row, its tunnel and its audit, leaving the
        // predecessor unchanged. Count that refusal separately through
        // `.skippedWithPartialWrite` (the case keeps its name). This also handles
        // qualified notes re-run after a refused bulk batch; no reconciliation
        // pass is needed because the failed capture is atomic.
        let drawer: Drawer
        do {
            drawer = try await kit.capture(handle, frame, mode: .regular, now: now)
        } catch {
            guard let reason = Self.disciplineViolationReason(error) else { throw error }
            // Preserve the typed case's display reason; lineage determines which
            // skip counter receives the refusal, not text inside the reason.
            return isUpdate
                ? .skippedWithPartialWrite(reason: reason)
                : .skipped(reason: reason)
        }

        // Each FactIR triple becomes one KGFact anchored to the captured drawer.
        for fact in note.facts {
            _ = try await kit.captureKGFact(
                handle,
                subject: fact.subject,
                predicate: fact.predicate,
                object: fact.object,
                sourceDrawerID: drawer.id,
                now: now
            )
        }

        // Each (key, value) scope entry becomes a KGFact: subject `scope:<key>`,
        // predicate `has_value`, object `value`.
        for (key, value) in note.scope {
            _ = try await kit.captureKGFact(
                handle,
                subject: "scope:\(key)",
                predicate: "has_value",
                object: value,
                sourceDrawerID: drawer.id,
                now: now
            )
        }

        // Each tag becomes a KGFact (subject `tag:<t>`, predicate `tagged`, object the
        // drawer id) so it round-trips to `NoteIR.tags` on export.
        for tag in note.tags {
            _ = try await kit.captureKGFact(
                handle,
                subject: "tag:\(tag)",
                predicate: "tagged",
                object: drawer.id,
                sourceDrawerID: drawer.id,
                now: now
            )
        }

        // A non-"note" kind (exchange vocabulary such as "fact" or "journal") is filed
        // as a KGFact (subject `record:kind`, predicate `is`) and read back on export.
        if note.kind != "note" {
            _ = try await kit.captureKGFact(
                handle,
                subject: "record:kind",
                predicate: "is",
                object: note.kind,
                sourceDrawerID: drawer.id,
                now: now
            )
        }

        // Wing and room come from the node tree; they feed the tunnel endpoints and
        // the de-duplication signatures.
        let drawerNodeNames = try await kit.resolveNodeNames(
            handle, parentNodeIds: [drawer.parentNodeId])
        let drawerWing = drawerNodeNames[drawer.parentNodeId]?.wing ?? ""
        let drawerRoom = drawerNodeNames[drawer.parentNodeId]?.room ?? ""
        var tunnelsCreated = 0

        // Create a tunnel per wikilink, skipping any whose endpoint+label signature
        // already exists. The substrate's standalone tunnel capture is a bare insert,
        // so idempotency is keyed here on the signature.
        for link in note.links {
            let targetRoom = link.target.isEmpty ? "unresolved" : link.target
            let signature = Array(Self.tunnelSignature(
                sourceWing: drawerWing,
                sourceRoom: drawerRoom,
                targetRoom: targetRoom,
                label: link.raw,
                kind: .references
            ).utf8)
            guard !existingTunnelSignatures.contains(signature) else { continue }
            let tunnelFrame = TunnelCaptureFrame(
                sourceWing: drawerWing,
                sourceRoom: drawerRoom,
                targetWing: drawerWing,
                targetRoom: targetRoom,
                label: link.raw,
                addedBy: frame.addedBy,
                sourceDrawerId: drawer.id,
                targetDrawerId: nil,
                kind: .references,
                originClass: .imported
            )
            _ = try await kit.captureTunnel(handle, tunnelFrame, now: now)
            existingTunnelSignatures.insert(signature)
            tunnelsCreated += 1
        }

        return isUpdate
            ? .updated(tunnelsCreated: tunnelsCreated, fdcClassified: classified)
            : .written(tunnelsCreated: tunnelsCreated, fdcClassified: classified)
    }
}
