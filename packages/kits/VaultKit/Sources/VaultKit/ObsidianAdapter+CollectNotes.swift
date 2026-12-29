import Foundation

extension ObsidianAdapter {

    /// Append the notes in `folder` and the folders below it to `notes`.
    ///
    /// Every entry is opened relative to its held parent folder, never by
    /// path, so a folder swapped for a link at any point in the walk cannot
    /// redirect a read outside the vault. A name whose first Unicode scalar is
    /// `.`, or carrying the hidden flag, is skipped, as is a link or any entry
    /// that is neither a folder nor a regular file. A folder found a link or
    /// not a folder when it is opened is skipped, and a folder that cannot be
    /// opened or listed is skipped silently. A note found a link, or a FIFO or
    /// other non-regular file, when `readVaultWalkEntry` opens it is skipped
    /// and never read; a socket found at the open fails the walk with the
    /// open's error.
    ///
    /// - Parameters:
    ///   - relativeFolder: the vault-relative components of `folder` (empty at
    ///     the root).
    ///   - vaultURL: the vault root; each note's URL for `beforeRead` and for
    ///     error texts is built under it.
    ///   - includingPaths: the selected vault-relative paths, or `nil` for all.
    ///   - beforeRead: runs with each selected note's URL just before it is read.
    static func collectNotes(
        in folder: VaultFolderHandle,
        relativeFolder: [String],
        vaultURL: URL,
        includingPaths: Set<String>?,
        beforeRead: (URL) -> Void,
        into notes: inout [NoteIR]
    ) throws {
        guard let entries = try? listVaultFolder(folder) else { return }
        for entry in entries where entry.name.unicodeScalars.first != "." && !entry.hidden {
            let components = relativeFolder + [entry.name]
            switch entry.kind {
            case .folder:
                guard case .folder(let child)? = try? openVaultComponent(entry.name, in: folder, as: .folder) else {
                    continue
                }
                try collectNotes(
                    in: child, relativeFolder: components, vaultURL: vaultURL,
                    includingPaths: includingPaths, beforeRead: beforeRead, into: &notes
                )
            case .file:
                guard let note = try readNote(
                    entry.name, in: folder, relativePath: components.joined(separator: "/"),
                    vaultURL: vaultURL, includingPaths: includingPaths, beforeRead: beforeRead
                ) else { continue }
                notes.append(note)
            case nil:
                continue
            }
        }
    }

    /// The note for the regular file `name` in `folder`, or `nil` when the
    /// walk skips it: not a `.md` file, an OKF navigation file, outside the
    /// selection, or no longer a regular file when it is opened.
    private static func readNote(
        _ name: String,
        in folder: VaultFolderHandle,
        relativePath: String,
        vaultURL: URL,
        includingPaths: Set<String>?,
        beforeRead: (URL) -> Void
    ) throws -> NoteIR? {
        guard hasMarkdownSuffix(name) else { return nil }
        // Skip OKF navigation files: fromIR emits index.md for OKF
        // progressive disclosure, and log.md is the OKF diary name; neither
        // is a note. The stem loses every trailing `.md`, as in the Rust port.
        var stem = Substring(name)
        while hasMarkdownSuffix(stem) { stem = Substring(stem.utf8.dropLast(3)) }
        guard stem != "index", stem != "log" else { return nil }
        // Selection gate — placed before the read so an unselected note
        // costs a directory entry, not a file read plus a full parse.
        if let selected = includingPaths, !selected.contains(relativePath) { return nil }

        let url = vaultURL.appendingPathComponent(relativePath)
        beforeRead(url)
        guard let raw = try readVaultWalkEntry(name, in: folder, path: url) else { return nil }
        return noteIR(relativePath: relativePath, raw: raw)
    }
}
