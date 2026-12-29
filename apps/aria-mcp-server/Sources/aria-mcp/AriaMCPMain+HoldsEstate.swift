import Foundation

extension AriaMCPMain {
    /// Whether the SQLite file at `databaseURL` holds an estate: it exists, is
    /// a regular file (links followed), and is not zero-length. `run()` uses it
    /// for the frozen existence refusal only, before the posture is resolved:
    /// an absent or zero-length file is refused under frozen, since a frozen
    /// serve never creates an estate. An entry that is not a regular file (a
    /// directory, a link to one, a FIFO, a device) is no estate either,
    /// whatever its size: the posture probe reads a real directory as
    /// `.absent` and would mint a registered estate's first key, so frozen
    /// refuses it here first. The size read is the entry's own, so a link
    /// counts by its own length, not its target's. A failed `stat` skips the
    /// type check; a path whose attributes cannot be read counts as holding an
    /// estate, and the open that follows fails on an unreadable file. Whether
    /// a live serve creates an estate is decided by `checkedSQLiteStorage`, not
    /// by this predicate.
    static func holdsEstate(at databaseURL: URL) -> Bool {
        guard FileManager.default.fileExists(atPath: databaseURL.path) else { return false }
        var target = stat()
        if stat(databaseURL.path, &target) == 0, target.st_mode & S_IFMT != S_IFREG { return false }
        guard let attributes = try? FileManager.default.attributesOfItem(atPath: databaseURL.path),
              let size = attributes[.size] as? NSNumber else { return true }
        return size.int64Value > 0
    }
}
