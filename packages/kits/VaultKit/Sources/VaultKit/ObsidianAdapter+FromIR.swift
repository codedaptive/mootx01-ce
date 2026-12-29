import Foundation

extension ObsidianAdapter {
    public func fromIR(_ notes: [NoteIR], to vaultURL: URL) throws {
        try fromIR(notes, to: vaultURL, progress: nil)
    }

    /// Writes notes to the vault with optional per-item progress reporting.
    ///
    /// Fires `progress(processed, total)` every 100 items and at the final item.
    public func fromIR(_ notes: [NoteIR], to vaultURL: URL, progress: VaultProgress?) throws {
        try fromIR(notes, to: vaultURL, progress: progress, withholding: [])
    }

    /// Write the full projection's links and folder indexes, but leave withheld
    /// vault-relative note paths untouched while their resident rejection stands.
    /// Withheld notes still participate in name resolution and index membership.
    func fromIR(
        _ notes: [NoteIR], to vaultURL: URL, progress: VaultProgress?, withholding: Set<String>
    ) throws {
        let fm = FileManager.default
        try fm.createDirectory(at: vaultURL, withIntermediateDirectories: true)

        let keyByName = Self.keyByName(for: notes)

        // Track which folders receive at least one note, for index.md emission.
        var folderNotes: [String: [NoteIR]] = [:] // folder → notes in that folder

        let total = notes.count
        var processed = 0
        for note in notes {
            // The note is written at `<stableSourceKey>.md`, so the folder
            // tree mirrors the wing/room path that `DrawerMapping` encoded
            // into the key on export. Re-reading recovers the same
            // `stableSourceKey` and `originalPath` — this is what makes the
            // round-trip path-faithful without a second source of truth.
            let relativePath = note.stableSourceKey + ".md"
            // Containment gate: two-layer check before any filesystem write.
            // Layer 1 (lexical): containedVaultURL rejects traversal components
            // (..  / absolute markers / backslashes) before touching the disk.
            // Layer 2 (symlink): createContainedDirectory checks, before creating
            // anything, that the folder's deepest existing ancestor resolves
            // inside the vault root, catching pre-existing symlinks in the tree,
            // then rechecks the folder once it exists.
            let fileURL = try ObsidianAdapter.containedVaultURL(
                forRelativePath: relativePath, under: vaultURL)
            try ObsidianAdapter.createContainedDirectory(
                fileURL.deletingLastPathComponent(), under: vaultURL)
            if !withholding.contains(relativePath) {
                // Final target check: if a file already exists at fileURL, reject
                // it when it is a symbolic link. An attacker may pre-plant a symlink
                // at the exact export path (e.g. vault/Wing/Room/slug.md → /etc/passwd)
                // that survives the parent-folder containment check above; this guard
                // catches it before write follows the link outside the vault root.
                try ObsidianAdapter.ensureWritableFileTarget(fileURL, under: vaultURL)
                let text = ObsidianAdapter.render(note, pureObsidianLinks: pureObsidianLinks, keyByName: keyByName)
                try text.write(to: fileURL, atomically: true, encoding: .utf8)
            }

            // Record this note under its folder for index generation.
            let folder = (note.stableSourceKey as NSString).deletingLastPathComponent
            folderNotes[folder, default: []].append(note)

            processed += 1
            if let progress, processed % 100 == 0 || processed == total {
                progress(processed, total)
            }
        }

        // Emit one index.md per folder that contains notes. The index lists
        // child notes as standard-md links (OKF progressive-disclosure nav).
        // Folders are processed in deterministic (sorted) order. A folder whose
        // index path is a withheld note keeps that note's file: no index is written there.
        for folder in folderNotes.keys.sorted() {
            let indexRelative = folder.isEmpty ? "index.md" : "\(folder)/index.md"
            let childNotes = folderNotes[folder]!.sorted { $0.stableSourceKey < $1.stableSourceKey }
            var indexContent = "# Index\n\n"
            for child in childNotes {
                let filename = (child.stableSourceKey as NSString).lastPathComponent
                // Link text is the filename; path is relative within the same folder.
                indexContent += "- [\(filename)](\(filename).md)\n"
            }
            // Use the same containment gate as note writes.  The index folder
            // already exists (created when notes were written above), so
            // ensureContainedInVault can resolve symlinks immediately.
            let indexURL = try ObsidianAdapter.containedVaultURL(
                forRelativePath: indexRelative, under: vaultURL)
            try ObsidianAdapter.ensureContainedInVault(
                indexURL.deletingLastPathComponent(), under: vaultURL)
            // As for a withheld note, only the file check and the write are skipped.
            guard !withholding.contains(indexRelative) else { continue }
            // Same pre-existing-symlink guard applied to index files.
            try ObsidianAdapter.ensureWritableFileTarget(indexURL, under: vaultURL)
            try indexContent.write(to: indexURL, atomically: true, encoding: .utf8)
        }
    }
}
