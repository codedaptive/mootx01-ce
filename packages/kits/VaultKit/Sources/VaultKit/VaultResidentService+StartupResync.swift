import Foundation
import OSLog
import LocusKit

// Startup resync:
//   On `start()`, startup imports before exporting and seeds an actor-held
//   baseline before watching. Each exported note with no baseline is decided by
//   its stamp in `.moot/export-manifest.json` when the stamp is usable (S-36):
//   both sides changed is a conflict, as in `importVaultToEstate`. Without a usable stamp, S-35's
//   row match decides, and a body matching no row of a lineage that has rows
//   imports with a `BlockedVaultImport` record (`.importedWithoutStamp`). A note
//   an export skipped is decided the same way by the next import that reads it,
//   at startup or not. Every
//   cycle that sets a baseline stamps its path once its baselines are set (an
//   export whose vault write throws stamps only the notes that read back as their
//   rendered text), and pre-clears a path's row id before writing it, so a crash
//   mid-cycle leaves that path stampless once the pre-clear is written.

extension VaultResidentService {

    // MARK: - Startup resync

    /// Classify and import the vault, drain the vault edits made since
    /// `watchBaseline` with startup classification, then export the estate and
    /// seed its baselines. Returns the drain's snapshot, the watcher's baseline.
    /// A failed import retains startup classification until success, using the
    /// export's existing retry/defer policy.
    func performStartupResync(since watchBaseline: [String: Date]) async -> [String: Date] {
        syncedNotes.removeAll()
        readTexts.clear()
        stalePathTexts.removeAll()
        lastImportFailure = nil
        Self.log.info("VaultResidentService: startup resync begin")
        _ = await importVaultToEstate(
            changedPaths: nil, label: "startup-resync", classifyStartupNotes: true
        )
        let drained = await drainStartupWindow(since: watchBaseline)
        _ = await exportEstateToVault(label: "startup-resync")
        Self.log.info("VaultResidentService: startup resync complete")
        return drained
    }

    /// Preview the importer's frame resolution from the carried-lineage rows.
    /// `buildNoteFrame` decides moot_id versus FNV with its foreign-path hijack
    /// guard; export paths use the node names and slug. This is not the importer's
    /// whole-estate snapshot: `VaultBridge.existingDrawerState` uses a filtered
    /// recall, and the importer has a wider tombstone set. A divergence can only
    /// affect the superseded-match skip. All other notes, including a nil frame,
    /// take the ordinary import path and its authoritative checks.
    func startupMappedLineages(for notes: [NoteIR], in drawers: [Drawer]) async throws -> [String: UUID] {
        let believed = drawers.filter { $0.isCurrentlyBelieved && $0.tombstonedAt == nil }
        let nodeNames = try await kit.resolveNodeNames(handle, parentNodeIds: believed.map(\.parentNodeId))
        var contents: [UUID: String] = [:]
        var sensitivities: [UUID: AdjectiveSensitivity] = [:]
        var sourceKeys: [UUID: String] = [:]
        for drawer in believed {
            if contents[drawer.lineageID] == nil {
                contents[drawer.lineageID] = drawer.content
            }
            if drawer.adjectiveSensitivity.rawValue > (sensitivities[drawer.lineageID]?.rawValue ?? -1) {
                sensitivities[drawer.lineageID] = drawer.adjectiveSensitivity
            }
            if sourceKeys[drawer.lineageID] == nil, let names = nodeNames[drawer.parentNodeId] {
                let slug = DrawerMapping.slug(from: drawer.content, id: drawer.lineageID)
                sourceKeys[drawer.lineageID] = "\(names.wing)/\(names.room)/\(slug)"
            }
        }
        let lineageIDs = Set(contents.keys)
        let tombstones = Set(drawers.filter {
            $0.tombstonedAt != nil || $0.state == .tombstoned
        }.map(\.lineageID))
        let mapping = DrawerMapping()
        var resolved: [String: UUID] = [:]
        for note in notes {
            var report = ImportReport()
            if let mapped = mapping.buildNoteFrame(
                for: note, existingLineageIDs: lineageIDs,
                existingSensitivityByLineage: sensitivities, tombstonedLineageIDs: tombstones,
                existingContentByLineage: contents, existingStableSourceKeyByLineage: sourceKeys,
                report: &report
            ) {
                resolved[note.stableSourceKey] = mapped.frame.lineageID
            }
        }
        return resolved
    }

    enum StartupClassification: Sendable, Equatable {
        case importNormally
        case awaitExport
    }

    /// Classify startup bodies by non-tombstoned row matches (S-35). Believed
    /// matches use ordinary import so sensitivity raises still apply; superseded
    /// matches await export; a body matching no row imports. With no usable stamp
    /// this class decides the restart (`ResidentRestartDecision`).
    static func startupClassification(
        for note: NoteIR, lineage: UUID, in drawers: [Drawer]
    ) -> StartupClassification {
        let rows = drawers.filter {
            $0.lineageID == lineage && $0.tombstonedAt == nil && $0.state != .tombstoned
        }
        let body = note.flattenedBody
        if body == Self.believedDrawer(of: lineage, in: rows)?.content {
            return .importNormally
        }
        if rows.contains(where: { $0.state == .superseded && $0.content == body }) {
            return .awaitExport
        }
        return .importNormally
    }
}
