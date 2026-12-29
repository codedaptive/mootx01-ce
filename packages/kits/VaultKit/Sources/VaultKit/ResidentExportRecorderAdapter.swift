import Foundation

/// Export adapter that records the text it renders for each note, then writes
/// through the service's vault files, so a resident baseline holds the bytes the
/// export wrote rather than a later read of the file.
struct ResidentExportRecorderAdapter: WithholdingVaultAdapter {

    /// The adapter whose link setting renders notes, configured as `VaultBridge(kit:)` uses it.
    let base = ObsidianAdapter()

    /// Where the rendered notes are recorded for the service.
    let record: ResidentExportRecord

    /// The service's vault files, which write the vault and its manifest.
    let files: any ResidentVaultFiles

    /// The export's instant, the time of its manifest pre-clear.
    let stampedAt: Date

    /// Refuse reads: resident imports use `ResidentImportSnapshotAdapter`.
    func toIR(vaultURL: URL) throws -> [NoteIR] {
        throw VaultKitError.adapterError("Resident export recorders do not support vault reads")
    }

    /// Write without progress reporting.
    func fromIR(_ notes: [NoteIR], to vaultURL: URL) throws {
        try fromIR(notes, to: vaultURL, progress: nil)
    }

    /// Write every note, withholding none.
    func fromIR(_ notes: [NoteIR], to vaultURL: URL, progress: VaultProgress?) throws {
        try fromIR(notes, to: vaultURL, progress: progress, withholding: [])
    }

    /// Render and record only non-withheld notes, pre-clear their manifest row ids,
    /// then write through the service's vault files with the withheld paths. The
    /// full-set name map keeps links identical to an export without holds, and a
    /// withheld note never establishes a baseline.
    func fromIR(
        _ notes: [NoteIR], to vaultURL: URL, progress: VaultProgress?, withholding: Set<String>
    ) throws {
        let keyByName = ObsidianAdapter.keyByName(for: notes)
        let rendered: [ResidentExportedNote] = notes.compactMap { note in
            let path = note.stableSourceKey + ".md"
            guard !withholding.contains(path), let lineage = note.mootID else { return nil }
            return ResidentExportedNote(
                lineageID: lineage,
                vaultPath: path,
                text: ObsidianAdapter.render(
                    note, pureObsidianLinks: base.pureObsidianLinks, keyByName: keyByName
                ),
                estateContent: note.flattenedBody
            )
        }
        record.rendered(rendered)
        ResidentManifestStamps.preclear(
            Dictionary(rendered.map { ($0.vaultPath, $0.text) }) { _, last in last },
            in: files, stampedAt: stampedAt
        )
        try files.write(notes, progress: progress, withholding: withholding)
        record.markWritten()
    }
}
