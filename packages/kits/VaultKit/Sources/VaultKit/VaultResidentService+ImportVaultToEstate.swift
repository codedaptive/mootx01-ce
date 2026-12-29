import Foundation
import CryptoKit
import OSLog

// Direction 1 — vault→estate: VaultWatcher fires when .md files change.
//   Candidate notes are read once and screened for private/protected marks
//   and restricted/secret lineages. VaultBridge imports only that snapshot
//   (only changed notes are candidates for an incremental import). Each
//   survivor's file is read once more for its baseline text and must parse
//   to the screened note; a mismatch fails the batch, which is retried.
//
// Conflict policy — estate-is-authority:
//   When the vault and the estate both changed a note since its last sync,
//   the vault text is not imported. The event is recorded as a
//   ResidentConflict and surfaced in `pendingConflicts`; it is NEVER
//   auto-resolved silently. The baseline estate body advances to the current
//   estate body, so one event is recorded once; the baseline vault text
//   advances too when the change is at the synced path. An exportable estate
//   version is then written to its estate-projected vault path; a
//   non-exportable version stays out of the vault, and the vault text stays.
//   Only an export moves a lineage's baseline path. An edit at a path an
//   export moved the lineage away from is recorded once per distinct text and
//   is not imported. A human rename or copy to a new path keeping moot_id
//   imports with no conflict unless the estate body also changed since the
//   lineage's baseline. It does not move the baseline path, so a later
//   vault-only edit to either file imports. An unchanged body stays in the
//   moot_id lineage; the moot_id hijack guard in DrawerMapping files an edited
//   body under its path lineage.
//
// This file is over 150 lines because importVaultToEstate is one function of
// 227 lines (266 with its doc comment): splitting its body would be a logic
// edit, so it stays whole.

extension VaultResidentService {

    /// Import a screened snapshot of vault notes into the estate, including any
    /// outstanding failed scope. Nil `changedPaths` screens the full vault;
    /// otherwise only the specified and failed vault-relative paths are screened.
    /// Only after both marking and lineage screens complete, rejected paths are
    /// held against export. A rejection records one `BlockedVaultImport` when its path first becomes held,
    /// and again each time the rejected text at a held path changes. Never note text. A passing or absent note releases its
    /// hold inside this screen's scope; other paths keep their holds. A failed
    /// lineage lookup leaves every hold untouched. A survivor whose file no longer
    /// parses to its screened note aborts before any survivor imports or records a
    /// conflict; the completed screen's holds still apply.
    /// A note whose text equals its baseline, such as the service's own export
    /// write, is skipped at its synced path. A double change, or an edit to a
    /// previously synced path an export moved the lineage away from, is a conflict
    /// and not imported. A human rename or copy keeping moot_id at a new path
    /// imports with no conflict unless the estate body also changed. An unchanged
    /// body keeps the moot_id lineage; an edited one is filed under its path
    /// lineage by the moot_id hijack guard in `DrawerMapping.buildNoteFrame`. An
    /// import never moves a baseline path: it sets a lineage's baseline only when
    /// the lineage has none or is synced at that path, and a double change at a
    /// new path advances only the baseline estate body. An exportable double
    /// change is written back through the export privacy fence.
    /// Each survivor's reread text is kept in `readTexts` for the export's recheck.
    /// The startup call, the startup drain of vault edits made after it read the
    /// vault, and any import while a startup-scope failure stands, decide each
    /// note with no baseline by `ResidentRestartDecision`; any other import decides
    /// only the notes with no baseline at a path an export skipped and no successful import has
    /// read since (a successful import settles the paths it read). A usable
    /// manifest stamp records a double change as a conflict (estate kept, write-back
    /// when exportable), imports a vault-only change, and skips an estate-only or
    /// no change. Without a usable stamp, a believed-body match follows the ordinary
    /// import path, which skips an unchanged body or applies a sensitivity raise; a
    /// superseded, non-tombstoned row match waits for startup export; a body
    /// matching no row of a lineage that has rows imports and, once the import returns, is recorded as a
    /// `BlockedVaultImport` with `.importedWithoutStamp`, holding nothing. Outside
    /// an outstanding startup-scope failure, watcher deltas, manual checks and
    /// retries after a non-startup failure keep ordinary no-baseline import
    /// behaviour for every note not at such a skipped path. Paths about to import have their manifest row ids pre-cleared;
    /// each path given a baseline is stamped, and the stamps are merged before any
    /// conflict write-back.
    func importVaultToEstate(
        changedPaths requestedPaths: [String]?, label: String, classifyStartupNotes: Bool = false
    ) async -> ReconcileReport {
        var result = ReconcileReport()
        let failureBeingRetried = lastImportFailure?.generation
        let classify = classifyStartupNotes || (lastImportFailure?.classifyStartupNotes ?? false)
        let changedPaths = importPathsIncludingFailure(requestedPaths.map(Set.init))
        do {
            let notes = try files.notes(includingPaths: changedPaths)
            let markedSurvivors = ResidentInboundScreen.markedSurvivors(notes)
            let candidates = markedSurvivors.map { note in
                (note: note, lineages: ResidentInboundLineageIDs.ids(for: note))
            }
            let lineageIDs = candidates.reduce(into: Set<UUID>()) {
                $0.formUnion($1.lineages)
            }
            await importHook?(.beforeLineageLookup)
            let existingDrawers = try await kit.drawers(
                in: handle, carryingLineages: Array(lineageIDs)
            )
            let protectedLineages = Set(existingDrawers.filter {
                $0.adjectiveSensitivity == .restricted || $0.adjectiveSensitivity == .secret
            }.map(\.lineageID))
            let survivors = candidates.compactMap { candidate -> NoteIR? in
                guard candidate.lineages.isDisjoint(with: protectedLineages) else {
                    Self.log.notice("VaultResidentService: inbound note rejected (existing restricted or secret lineage): \(candidate.note.stableSourceKey, privacy: .private).md")
                    return nil
                }
                return candidate.note
            }
            // Commit the screen verdict only after both stages finish. In
            // particular, a failed lineage lookup must not change any hold.
            let now = self.now()
            let survivorPaths = Set(survivors.map { $0.stableSourceKey + ".md" })
            let rejectedPaths = Set(notes.map { $0.stableSourceKey + ".md" }).subtracting(survivorPaths)
            for path in changedPaths ?? Set(blockedImportDigests.keys) where !rejectedPaths.contains(path) {
                blockedImportDigests[path] = nil
            }
            for path in rejectedPaths.sorted() {
                let held = blockedImportDigests.keys.contains(path)
                let digest = (try? files.text(at: path)).map { SHA256.hash(data: Data($0.utf8)) }
                let recordRejection: Bool
                if let digest, let knownDigest = blockedImportDigests[path] ?? nil {
                    recordRejection = digest != knownDigest
                } else {
                    // Recovering a first unreadable digest does not establish a
                    // different rejected text, so the standing hold records once.
                    recordRejection = !held
                }
                if recordRejection {
                    blockedImports.append(BlockedVaultImport(vaultPath: path, detectedAt: now))
                }
                if let digest {
                    blockedImportDigests.updateValue(digest, forKey: path)
                } else {
                    // A failed contained read is still a rejection, not a batch
                    // failure. Keep its hold and leave any known digest unchanged.
                    if !held { blockedImportDigests.updateValue(nil, forKey: path) }
                    Self.log.notice("VaultResidentService: rejected note read failed; export remains held: \(path, privacy: .private)")
                }
            }
            // NoteIR keeps no source bytes, so each survivor's file is read once more
            // and must parse to the screened note. The baseline text is then a text
            // whose parse is exactly what is imported. A file changed since the
            // screen fails the batch, which is retried with its paths.
            var vaultTexts: [String: String] = [:]
            for note in survivors {
                let path = note.stableSourceKey + ".md"
                let text = try files.text(at: path)
                let (frontmatter, body) = ObsidianAdapter.splitFrontmatter(text)
                guard frontmatter == note.frontmatter, body == note.flattenedBody else {
                    throw VaultKitError.adapterError("Resident import: a vault note changed while it was read")
                }
                vaultTexts[path] = text
            }
            readTexts.recordReads(vaultTexts)
            let (startupLineages, restartManifest) = try await restartInputs(
                for: survivors, in: existingDrawers, classify: classify
            )
            await importHook?(.beforeImport)
            var imports: [NoteIR] = []
            var needsWriteBack = false
            var stamps = ResidentManifestStamps()
            var stamplessPaths: [String] = []
            for note in survivors {
                let path = note.stableSourceKey + ".md"
                guard let text = vaultTexts[path] else { continue }
                // Prefer the lineage synced at this path, then one synced at another
                // path, such as the moot_id after a human rename or copy. Only a path
                // an export moved the lineage away from is stale; a new path alone is
                // no conflict.
                let lineages = ResidentInboundLineageIDs.ids(for: note).sorted { $0.uuidString < $1.uuidString }
                if let lineage = lineages.first(where: { syncedNotes[$0]?.vaultPath == path }) ??
                    lineages.first(where: { syncedNotes[$0] != nil }),
                   let synced = syncedNotes[lineage] {
                    if synced.vaultPath != path, let staleText = stalePathTexts[path],
                       let drawer = Self.believedDrawer(of: lineage, in: existingDrawers) {
                        // A file left behind when an export moved the lineage never
                        // imports. Its last agreed or contested text is not another event.
                        guard text != staleText else { continue }
                        pendingConflicts.append(ResidentConflict(
                            lineageID: lineage, vaultPath: path,
                            estateContent: drawer.content, detectedAt: now
                        ))
                        result.conflictsResolved += 1
                        stalePathTexts[path] = text
                        continue
                    }
                    // Only unchanged text at the synced path is skipped; a new path is checked.
                    guard path != synced.vaultPath || text != synced.vaultText else { continue }
                    if let drawer = Self.believedDrawer(of: lineage, in: existingDrawers),
                       drawer.content != synced.estateContent {
                        // Double change. The baseline estate body advances, so a fenced,
                        // deferred or failed write-back cannot record it again. The vault
                        // text advances only at the synced path: a new path keeps the
                        // synced path and text, because only an export moves the path.
                        pendingConflicts.append(ResidentConflict(
                            lineageID: lineage, vaultPath: path,
                            estateContent: drawer.content, detectedAt: now
                        ))
                        result.conflictsResolved += 1
                        let baselineText = path == synced.vaultPath ? text : synced.vaultText
                        setBaseline(
                            SyncedNote(estateContent: drawer.content, vaultPath: synced.vaultPath, vaultText: baselineText),
                            for: lineage
                        )
                        stamps.stamp(path: synced.vaultPath, vaultText: baselineText, drawerID: drawer.id)
                        if !isVaultFenced(exportability: drawer.exportability) {
                            needsWriteBack = true
                        }
                        continue
                    }
                } else if let lineage = startupLineages[note.stableSourceKey] {
                    // The preview honours the foreign-path moot_id guard. The stamp, when
                    // usable, decides the restart (S-36); otherwise S-35's row rules do.
                    switch ResidentRestartDecision.decide(
                        for: note, lineage: lineage, vaultText: text, manifest: restartManifest, drawers: existingDrawers
                    ) {
                    case .conflict:
                        guard let drawer = ResidentRestartDecision.believedRow(of: lineage, in: existingDrawers) else { continue }
                        pendingConflicts.append(ResidentConflict(
                            lineageID: lineage, vaultPath: path, estateContent: drawer.content, detectedAt: now
                        ))
                        result.conflictsResolved += 1
                        setBaseline(SyncedNote(estateContent: drawer.content, vaultPath: path, vaultText: text), for: lineage)
                        stamps.stamp(path: path, vaultText: text, drawerID: drawer.id)
                        needsWriteBack = needsWriteBack || !isVaultFenced(exportability: drawer.exportability)
                        continue
                    case .awaitExport, .unchanged: continue
                    case .importWithoutStamp: stamplessPaths.append(path)
                    case .importNote: break
                    }
                }
                imports.append(note)
            }
            ResidentManifestStamps.preclear(
                imports.reduce(into: [:]) { $0[$1.stableSourceKey + ".md"] = vaultTexts[$1.stableSourceKey + ".md"] },
                in: files, stampedAt: now
            )
            let importBridge = VaultBridge(
                kit: kit, adapter: ResidentImportSnapshotAdapter(notes: imports)
            )
            let report: ImportReport
            if let paths = changedPaths {
                report = try await importBridge.importVault(
                    at: vaultURL,
                    includingPaths: paths,
                    into: handle,
                    now: now,
                    mode: .background
                )
            } else {
                report = try await importBridge.importVault(
                    at: vaultURL,
                    into: handle,
                    now: now,
                    mode: .background
                )
            }
            result.syncCount = report.drawersWritten + report.drawersUpdated
            // Recorded for the operator only: no hold, so export to the path goes on (S-545).
            blockedImports += stamplessPaths.map {
                BlockedVaultImport(vaultPath: $0, detectedAt: now, reason: .importedWithoutStamp)
            }
            // Only an actual believed matching drawer establishes agreement; a
            // skipped/tombstoned or rejected explicit identity is not a sync. An
            // import sets a lineage's baseline only when it has none or it is at this
            // path: a rename or copy never moves the baseline path, only an export does.
            let importedLineages = imports.reduce(into: Set<UUID>()) {
                $0.formUnion(ResidentInboundLineageIDs.ids(for: $1))
            }
            let importedDrawers = try await kit.drawers(
                in: handle, carryingLineages: Array(importedLineages)
            )
            for note in imports {
                let path = note.stableSourceKey + ".md"
                guard let text = vaultTexts[path] else { continue }
                let lineages = ResidentInboundLineageIDs.ids(for: note)
                for drawer in importedDrawers where lineages.contains(drawer.lineageID) &&
                    drawer.isCurrentlyBelieved && drawer.content == note.flattenedBody &&
                    (syncedNotes[drawer.lineageID]?.vaultPath ?? path) == path {
                    setBaseline(
                        SyncedNote(estateContent: drawer.content, vaultPath: path, vaultText: text),
                        for: drawer.lineageID
                    )
                    stamps.stamp(path: path, vaultText: text, drawerID: drawer.id)
                }
            }
            // Committed before any conflict write-back, so that export's stamp of a path wins.
            stamps.commit(to: files, stampedAt: now)
            readTexts.settle(Set(vaultTexts.keys))
            if lastImportFailure?.generation == failureBeingRetried {
                lastImportFailure = nil
            }
            Self.log.info("VaultResidentService [\(label, privacy: .public)] import: written=\(report.drawersWritten, privacy: .public) updated=\(report.drawersUpdated, privacy: .public) skipped=\(report.itemsSkipped, privacy: .public)")
            if needsWriteBack, lastImportFailure == nil {
                _ = await writeEstateToVault(label: label + "-conflict", now: now)
            }
        } catch {
            lastImportFailure = FailedImport(
                paths: importPathsIncludingFailure(changedPaths), generation: nextGeneration(),
                classifyStartupNotes: classify
            )
            Self.log.error("VaultResidentService [\(label, privacy: .public)] import failed: \(error, privacy: .public)")
        }
        return result
    }
}
