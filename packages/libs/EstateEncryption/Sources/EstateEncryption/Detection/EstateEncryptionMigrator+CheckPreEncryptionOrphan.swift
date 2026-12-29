import Foundation

extension EstateEncryptionMigrator {
    /// Refuses a first-run create when a `.pre-encryption` aside is left beside a
    /// canonical estate file that is absent or zero-length (R-93). The aside is the
    /// plaintext original that a swap moved aside and did not bring back. Creating a
    /// new estate at the canonical path would leave it stranded, so the check throws
    /// `MigrationError.preEncryptionOrphan(recovery:)`, with the aside's path text as
    /// `recovery`. Nothing is created.
    ///
    /// The procedure, in order:
    /// 0. Build the aside from the path text with `preEncryptionAsidePath(for:)`. A nil
    ///    result means the path names no estate file (the empty path, `/`, or a path
    ///    whose last component is `..`). The check passes with no `stat` or `lstat` at
    ///    all. A relative path is joined to the working directory first.
    /// 1. `stat` the canonical path as given. Links are followed, so the entry judged is
    ///    the one the open would reach.
    ///    - `ENOENT`, which is an absent name or a dangling link (its target is absent),
    ///      or a regular file of length zero, reached directly or through a link: go to
    ///      step 2.
    ///    - Any other success (a regular file with bytes in it, a directory, a FIFO, or a
    ///      link to one of these): the canonical estate is present, so the check passes.
    ///    - Any other failure (`ENOTDIR`, `ELOOP`, `EACCES`, `ENAMETOOLONG`): absence is
    ///      not proven, so the check passes.
    /// 2. `lstat` the aside, exact bytes, links not followed. `ENOENT` passes. An entry
    ///    of any kind, including a dangling symbolic link, refuses. So does any other
    ///    failure, because an entry may be there.
    ///
    /// Why a zero-length file goes on to the aside test: SQLite opens a zero-length file
    /// as a fresh, empty database, so an open would create a new estate at the canonical
    /// path and strand the aside's data. Such a file refuses only when the aside is
    /// present. With no aside there is nothing to strand, and the check passes.
    ///
    /// Why a link is judged by what it reaches: a link at the canonical name is the entry
    /// the open would follow, so the guard judges the file the open would reach. A link to
    /// a non-empty file passes, because the estate it reaches is present. A dangling link
    /// goes on to the aside test, because the open creates the missing target as a new
    /// estate. A link to a zero-length file goes on for the same reason as the file itself.
    ///
    /// Why step 1 probes the path text as given, not the built aside: the kernel resolves
    /// the path the same way for this `stat` and for the open that would follow it. A path
    /// rewritten as text first could name a different entry from the one the open uses.
    ///
    /// The refusal's `recovery` is the built aside's path text, which is the path step 2
    /// probed. Only the canonical name and the aside's own name are probed. The `-wal`,
    /// `-shm` and `-journal` siblings are never looked at (R-92 filter discipline). The
    /// check is read-only: it creates, opens, renames and removes nothing. It is not
    /// behind `MOOTX01_HARNESS_KEYFILE`, so every build carries it.
    ///
    /// A caller that is about to open or create the estate file calls this before it
    /// writes anything.
    public static func checkPreEncryptionOrphan(at url: URL) throws {
        guard let aside = preEncryptionAsidePath(for: url.path) else {
            return
        }

        // stat follows a link at the canonical name, because that link is the entry the
        // open would follow: the judgment is made on the file the open would reach. A
        // dangling link fails with ENOENT and goes on to the aside test, since the open
        // would create its missing target as a new estate. errno is read straight after
        // the failing call: any later call may overwrite it.
        var canonical = stat()
        if stat(url.path, &canonical) == 0 {
            guard canonical.st_mode & S_IFMT == S_IFREG && canonical.st_size == 0 else {
                return
            }
        } else if errno != ENOENT {
            return
        }

        var asideEntry = stat()
        if lstat(aside, &asideEntry) != 0 && errno == ENOENT {
            return
        }
        throw MigrationError.preEncryptionOrphan(recovery: aside)
    }

    public static func preEncryptionAsidePath(for path: String) -> String? {
        guard !path.isEmpty else { return nil }
        let absolute: String
        if path.hasPrefix("/") {
            absolute = path
        } else if let directory = currentDirectoryText(), !directory.isEmpty {
            absolute = directory + "/" + path
        } else {
            absolute = path
        }
        var names = absolute.split(separator: "/").map { String($0) }.filter { $0 != "." }
        guard let last = names.popLast(), last != ".." else {
            return nil
        }
        names.append(last + ".pre-encryption")
        return (absolute.hasPrefix("/") ? "/" : "") + names.joined(separator: "/")
    }

    /// The process's working directory as text, read with `getcwd`. Returns nil when
    /// `getcwd` fails. Passing a nil buffer makes `getcwd` allocate one of the size the
    /// path needs, so a long path comes back whole rather than truncated.
    private static func currentDirectoryText() -> String? {
        guard let raw = getcwd(nil, 0) else { return nil }
        defer { free(raw) }
        return String(cString: raw)
    }
}
