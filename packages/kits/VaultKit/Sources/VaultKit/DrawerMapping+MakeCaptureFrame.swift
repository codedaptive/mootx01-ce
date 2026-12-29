import Foundation
import GeniusLocusKit
import LocusKit

// DrawerMapping.makeCaptureFrame, the CaptureFrame built for one imported note.
// Over 150 lines: makeCaptureFrame is one 130-line function, kept whole.
extension DrawerMapping {

    /// Build the `CaptureFrame` for a note. Returns the frame plus whether
    /// a real classification (explicit frontmatter `udc`) was used, as
    /// opposed to the `"000"` unclassified sentinel.
    ///
    /// Pure with respect to the substrate. FDC classification for notes
    /// without an explicit frontmatter `udc` happens in the GeniusLocusKit
    /// capture seam (one-door principle), not here.
    ///
    /// ## Identity resolution (Decision cp-vault-bidir)
    ///
    /// The `lineageID` on the frame is resolved in priority order:
    ///   1. `note.mootID`, the stable lineage UUID stamped on export. It wins over
    ///      the filename-derived hash, so a file can be renamed without breaking
    ///      the round-trip identity.
    ///   2. The frontmatter `moot_id` string parsed as a UUID (fallback for notes
    ///      where `mootID` was not propagated in-process).
    ///   3. `lineageID(forStableSourceKey:)`, FNV-1a over the vault path, for
    ///      human notes that VaultKit never exported.
    func makeCaptureFrame(for note: NoteIR, content: String) -> (CaptureFrame, classified: Bool) {
        // ## Structural-keys allowlist (injection defense)
        //
        // Only a named set of frontmatter keys affects placement, identity, or
        // privilege. Any other key is not read here, so a forged extra key
        // (e.g. a newline in a room name that escaped export-side quoting) cannot
        // alter the capture frame.
        //
        // STRUCTURAL keys consumed:
        //   room, wing, udc, addedBy, embeddingModelID, moot_id,
        //   wikidataQID, sensitivity,
        //   captureChannel (informational, not re-honored on import),
        //   contentKind (informational, not re-honored on import),
        //   created (→ eventTime via originDate), type (OKF tag, ignored).
        //
        // The export-side YAML quoting (`ObsidianAdapter.yamlScalarQuote`) is the
        // primary defense; unknown keys being inert is the secondary one.
        //
        // Room resolution, in priority order:
        //   1. Explicit frontmatter `room`. Round-trip identity; always wins.
        //   2. Wing-stripped pathComponents: when the first path component equals the
        //      `wing` frontmatter value, it is the wing folder and is dropped. E.g. a
        //      note at "Professional/consulting/note.md" with `wing: Professional`
        //      maps to room = "consulting".
        //   3. Full hierarchy from `pathComponents` joined with "/" when more than one
        //      component remains (["projects","alpha","notes"] → "projects/alpha/notes").
        //   4. The leaf of `originalPath` (back-compat for callers that supply only
        //      originalPath).
        //   5. Hard default "imported" so I-5's non-empty room guard always holds.
        //
        // Wing resolution: `CaptureFrame.wing` routes the drawer into a named wing
        // at capture time. Priority order:
        //   1. Frontmatter `wing`. Always written by VaultKit on export, so a
        //      round-trip import restores the original wing.
        //   2. The first component of pathComponents when no frontmatter wing key is
        //      present, for human notes in `<wing>/<room>/<file>.md` folders.
        //   3. nil, which falls through to the estate's `defaultWingName` ("Agentic
        //      Memory") at the capture seam. Notes with no wing context are not
        //      misassigned.
        let roomCandidate: String
        if let explicit = note.frontmatter["room"], !explicit.isEmpty {
            roomCandidate = explicit
        } else {
            let components = note.pathComponents
            let wingKey = note.frontmatter["wing"] ?? ""
            let contentComponents: [String]
            if !wingKey.isEmpty, components.first == wingKey, components.count > 1 {
                contentComponents = Array(components.dropFirst())
            } else {
                contentComponents = components
            }

            if contentComponents.count > 1 {
                roomCandidate = contentComponents.joined(separator: "/")
            } else {
                roomCandidate = contentComponents.first
                    ?? note.originalPath.split(separator: "/").last.map(String.init)
                    ?? ""
            }
        }
        let room = roomCandidate.isEmpty ? "imported" : roomCandidate

        let addedByValue = Self.importedActor(nonEmpty(note.frontmatter["addedBy"]), fallback: addedBy)
        let modelValue = nonEmpty(note.frontmatter["embeddingModelID"]) ?? embeddingModelID

        // UDC: explicit frontmatter `udc` (preserved as-is), else the "000" sentinel.
        // Classification happens in the GeniusLocusKit capture seam (one-door
        // principle): a "000" frame with non-empty content is classified there via
        // EideticLib.lookup. A non-sentinel anchor passes through unchanged.
        let resolvedUDC = nonEmpty(note.frontmatter["udc"])
        let classified = resolvedUDC != nil
        let udcCode = resolvedUDC ?? fallbackUDC

        var flags: DrawerFeatureFlags = []
        if !note.links.isEmpty { flags.insert(.hasLinks) }
        if note.source != nil { flags.insert(.hasAttachments) }
        // Vault-class (LocusKit operational bit 30, rulings J2 A and V1 A): every drawer
        // a vault import captures is marked, so the Jev judge's gate keeps its text on
        // the device. This is the one frame builder behind every vault import path.
        // `VaultClassMarker` backfills the bit on existing drawers. Bit 18 is the
        // reserved locked zone and is not set.
        flags.insert(.isVaultClass)

        let resolvedLineageID: UUID = note.mootID
            ?? nonEmpty(note.frontmatter["moot_id"]).flatMap { UUID(uuidString: $0) }
            ?? Self.lineageID(forStableSourceKey: note.stableSourceKey)

        // Frontmatter `wing` is authoritative for round-trip import. Notes without it
        // get nil, which the capture seam maps to `defaultWingName`.
        let resolvedWing: String? = nonEmpty(note.frontmatter["wing"])

        var frame = CaptureFrame(
            content: content,
            channel: .importedFile,
            room: room,
            latticeAnchor: LatticeAnchor(
                udcCode: udcCode,
                wikidataQID: nonEmpty(note.frontmatter["wikidataQID"])
            ),
            addedBy: addedByValue,
            embeddingModelID: modelValue,
            // Tier from the IR when the adapter supplies one. Absent or unrecognised
            // labels fall back to `.normal` rather than failing the import.
            sensitivity: nonEmpty(note.frontmatter["sensitivity"])
                .flatMap(Self.sensitivity(fromLabel:)) ?? .normal,
            kind: .prose,
            // Provenance: imported from a file. SourceType.imported (raw 2)
            // and Channel.fileImport (raw 3) record the import origin.
            provenanceChannel: .fileImport,
            sourceType: .imported,
            lineageID: resolvedLineageID,
            // Origin date limited to the RFC-3339 round-trippable range, so an
            // out-of-range `created` value (year 0 or 58432) cannot become a poison
            // timestamp. Out-of-range dates become nil; capture then uses the
            // caller's `now` as the event time. PersistenceKit's
            // ISO8601.epochMilliseconds(from:) is the canonical write-side guard
            // and logs its clamp.
            eventTime: note.originDate?.date.flatMap { d in
                let secs = d.timeIntervalSince1970
                if secs < -62_135_596_800 || secs > 253_402_300_799 {
                    return nil
                }
                return d
            },
            featureFlags: flags
        )
        // nil routes to `defaultWingName` at the capture seam.
        frame.wing = resolvedWing
        return (frame, classified: classified)
    }
}
