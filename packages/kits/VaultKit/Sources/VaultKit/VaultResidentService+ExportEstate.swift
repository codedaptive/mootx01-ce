import Foundation
import OSLog

// Direction 2 — estate→vault: Each estate-poll tick drains vault deltas and retries a
//   failed import, then exports drawers unless that import still fails (K-247). Poll interval is
//   set by the caller (default 60 s). Just before writing, the export compares
//   each note's file with the text the service last read or wrote there and
//   skips a note whose file changed; the next poll's import decides it.
//   GeniusLocusKit has no push-notification API for write events; polling
//   is the correct cross-platform implementation.
//
// Privacy fence: ONLY drawers with AdjectiveExportability == .public_
//   ever cross to the vault. Enforced by passing VaultExportScope.exportable
//   to every VaultBridge.export call. Non-exportable drawers are never
//   written to the vault regardless of event ordering.

extension VaultResidentService {

    // MARK: - Estate→vault (export direction)

    /// One admitted cycle: drain vault deltas, retry any failed import, then export only if
    /// no import failure is still outstanding (K-247). Retrying a failed startup scope
    /// retains its startup row classification. No other resident cycle can consume a
    /// delta or export during this sequence. Inner calls do not reacquire the cycle gate.
    /// Screen-rejected notes are never imported or conflict-checked. Export leaves
    /// their paths untouched while the rejection stands, without holding other paths.
    /// A rejection records one policy-blocked import in `blockedImports` when its path first becomes held,
    /// and again each time the rejected text at a held path changes (path and time, never note text). A passing screen
    /// or a note leaving its path releases that path's hold, but keeps the record.
    /// A note whose file changed after the service last read or wrote it is not written; the next
    /// poll imports it or records its conflict.
    /// Return exported-note counts plus drain/retry conflicts and blocked deletions.
    func exportEstateToVault(label: String) async -> ReconcileReport {
        var inbound = await pollVault()
        if let failure = lastImportFailure {
            let retried = await importVaultToEstate(
                changedPaths: failure.paths.map { $0.sorted() }, label: label + "-retry"
            )
            inbound.conflictsResolved += retried.conflictsResolved
        }
        guard lastImportFailure == nil else {
            Self.log.error("VaultResidentService [\(label, privacy: .public)] export deferred after failed vault import")
            return ReconcileReport(
                conflictsResolved: inbound.conflictsResolved,
                vaultDeletionsBlocked: inbound.vaultDeletionsBlocked
            )
        }
        var result = await writeEstateToVault(label: label, now: now())
        result.conflictsResolved = inbound.conflictsResolved
        result.vaultDeletionsBlocked = inbound.vaultDeletionsBlocked
        return result
    }

    /// Export through the .exportable privacy fence, withholding paths held by the
    /// inbound screen and paths whose file changed since the service last read or
    /// wrote it: right after the projection, before any write, each other note's
    /// current file is compared with `readTexts`, and a differing one is skipped
    /// and marked so the next import that reads it decides it (a vault-only edit
    /// imports, a both-sides edit is a conflict); a missing file is written
    /// again, as deletions are never applied. An edit landing between that
    /// recheck and the write is still replaced (BUG K-901).
    /// Withheld notes retain their vault text and get no export baseline, stamp,
    /// count or receipt entry; the full note set still supplies links and folder indexes.
    /// Set each written note's baseline, and its kept text, to its rendered text
    /// and estate body. When the whole vault write returns, no written file is
    /// read back, so an edit made after the write is never taken as agreed; a receipt failure after the
    /// writes is logged and the baselines still refresh. When the vault write
    /// throws partway (a note or folder index write), a note refreshes only if its
    /// file reads back as exactly its rendered text. A note written and then
    /// changed before that read keeps its old baseline, so a later tick may record
    /// a spurious conflict for it. Renames write the new path without deleting
    /// the old. Each rendered path's manifest row id is pre-cleared before the
    /// write; each path given a baseline is then stamped with its rendered text
    /// and the id of the row it was rendered from (`drawerIDByLineage`).
    func writeEstateToVault(label: String, now: Date) async -> ReconcileReport {
        var result = ReconcileReport()
        let record = ResidentExportRecord()
        let withholdingPaths = Set(blockedImportDigests.keys)
        // Value copies: the projection callback is @Sendable and runs off the actor.
        let readTexts = self.readTexts
        let files = self.files
        let bridge = VaultBridge(
            kit: kit,
            adapter: ResidentExportRecorderAdapter(record: record, files: files, stampedAt: now)
        )
        do {
            let report = try await bridge.export(
                estate: handle,
                to: vaultURL,
                scope: .exportable,   // privacy fence: never crosses non-exportable
                now: now,
                progress: nil,
                withholdingPaths: withholdingPaths,
                onProjection: { projection in
                    record.projected(projection.drawerIDByLineage)
                    let paths = Set(projection.notes.map { $0.stableSourceKey + ".md" }).subtracting(withholdingPaths)
                    let changed = readTexts.changedSinceRead(paths, in: files)
                    record.skip(changed)
                    return changed
                }
            )
            result.syncCount = report.notesExported
            Self.log.info("VaultResidentService [\(label, privacy: .public)] export: notes=\(report.notesExported, privacy: .public) excl-secret=\(report.excludedSecretTier, privacy: .public) excl-private=\(report.excludedPrivateTier, privacy: .public)")
        } catch {
            Self.log.error("VaultResidentService [\(label, privacy: .public)] export failed: \(error, privacy: .public)")
        }
        let (notes, drawerIDs, skipped, written) = record.snapshot()
        self.readTexts.skip(skipped)
        var stamps = ResidentManifestStamps()
        for note in notes {
            if !written {
                guard (try? files.text(at: note.vaultPath)) == note.text else { continue }
            }
            self.readTexts.wrote(path: note.vaultPath, text: note.text)
            setBaseline(
                SyncedNote(estateContent: note.estateContent, vaultPath: note.vaultPath, vaultText: note.text),
                for: note.lineageID
            )
            stamps.stamp(path: note.vaultPath, vaultText: note.text, drawerID: drawerIDs[note.lineageID])
        }
        stamps.commit(to: files, stampedAt: now)
        return result
    }
}
