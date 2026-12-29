import Foundation

extension EstateEncryptionMigrator {
    /// Remove a database file and its `-wal`, `-shm` and `-journal` siblings,
    /// best-effort. Every caller removes a database copy the code owns (the
    /// `.encrypting` copy, a copy under verification, a copy being swapped), so
    /// the journal belongs with it. `exportEncryptedCopy` refuses a destination
    /// that has any of these siblings, so a stale one left by an earlier run must
    /// go before the next export.
    ///
    /// Only an entry that `lstat` reports as something other than a directory is
    /// removed. A directory at any of these names is left in place with its
    /// contents, because a database file is never a directory and a recursive
    /// delete would destroy whatever the directory holds. A symbolic link is
    /// unlinked and never followed, so a link to a directory leaves the target
    /// intact. An export that meets a directory at a sibling name refuses the
    /// destination rather than deleting it.
    public static func removeDatabase(at url: URL) {
        let directory = url.deletingLastPathComponent()
        let paths = [url.path] + ["-wal", "-shm", "-journal"].map {
            directory.appendingPathComponent(url.lastPathComponent + $0).path
        }
        for path in paths {
            guard let type = entryFileType(atPath: path), type != S_IFDIR else { continue }
            // `unlink` removes a regular file or a symbolic link itself and never
            // follows a link. Best-effort: a failure is ignored, as before.
            _ = unlink(path)
        }
    }

    /// The file-type bits of the entry at `path`, read with `lstat` so a symbolic
    /// link reports as a link and is never followed. Nil when nothing is there or
    /// the entry cannot be read.
    static func entryFileType(atPath path: String) -> mode_t? {
        var info = stat()
        guard lstat(path, &info) == 0 else { return nil }
        return info.st_mode & S_IFMT
    }
}
