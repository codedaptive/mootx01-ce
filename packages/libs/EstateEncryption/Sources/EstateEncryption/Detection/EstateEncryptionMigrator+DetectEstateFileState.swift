import Foundation

extension EstateEncryptionMigrator {
    /// Classify the estate file at `url` by reading its first 16 bytes.
    ///
    /// Reads bytes DIRECTLY and never opens a SQLite connection. Two reasons:
    /// a connection cannot classify a file whose key the caller does not have,
    /// and opening one has side effects. Never guess by attempting an encrypted
    /// open and catching the error.
    ///
    /// The entry at the path is classified by `lstat` first, links not followed.
    /// A real directory there is `.absent`. An `lstat` failure is `.absent` only
    /// when `errno` is `ENOENT`, meaning nothing is at the path. Any other failure
    /// (`EACCES`, `ENOTDIR`, `ELOOP`, `ENAMETOOLONG`, `EIO`, ...) is `.ciphertext`,
    /// because an entry may exist there that cannot be inspected (C-2, I-3). An
    /// entry that is neither a regular file nor a link (a FIFO, a socket, a
    /// device) is `.ciphertext`
    /// and is never opened, because opening a FIFO for reading can block until
    /// a writer appears. A link is followed for the header read. A link whose
    /// target cannot be opened (a dangling link) is `.ciphertext`, never
    /// `.absent`: a caller that saw `.absent` would create an estate at the
    /// link's path.
    ///
    /// The open uses `O_NONBLOCK`, so a link to a FIFO with no writer does not
    /// block, and `O_NOCTTY` (R-67), so a link to a terminal does not make it
    /// the controlling terminal. `fstat` runs before any read, and a descriptor
    /// that is not a regular file is `.ciphertext` without its header being
    /// read. So a link to a directory, a FIFO, a terminal, or a device is
    /// `.ciphertext`, and only the first 16 bytes of a regular file decide
    /// `.plaintext` from `.ciphertext`.
    ///
    /// `.empty` (R-38) is decided on the path itself (R-46): a regular file of
    /// length zero by `lstat`, the same file by `fstat` once opened, with one
    /// link (R-55), and each `-wal` and `-journal` sibling absent or itself a
    /// zero-length regular file with one link (R-55).
    /// A link to an empty file, or to `/dev/null`, is `.ciphertext`, so no
    /// estate is created through a link. A hard link is another name for the
    /// same inode, so a zero-length file with a second name is `.ciphertext`
    /// at both names: no key is written into an inode another path reaches.
    ///
    /// This also guards a real hazard. The Keychain store's key minting does not
    /// classify the estate. Its directory forms (`createFirstKey(inDirectory:)`,
    /// `loadOrCreateKey(inDirectory:)`) scan for an encrypted estate under R-78 and
    /// refuse one, but a plaintext estate passes that scan, and the no-directory
    /// forms (`createFirstKey()`, `loadOrCreateKey()`) do not scan at all. A caller
    /// that reaches minting without classifying first would mint a key for a
    /// plaintext estate and then fail with SQLITE_NOTADB. Detection is what lets a
    /// caller notice the file is plaintext first. GeniusLocusKit's
    /// `EstateOpenPosture.resolve` classifies first, and reaches its key minting
    /// (`provideKey`, which calls the no-directory `createFirstKey()`) only for an
    /// absent or empty registered estate that does not declare plaintext. A
    /// ciphertext estate takes its existing key only.
    ///
    /// `.absent` and `.empty` do not on their own mean a first run. When a
    /// `<estate>.pre-encryption` aside sits beside the missing or zero-length canonical
    /// file (R-93), a caller about to create on `.absent` or `.empty` calls
    /// `checkPreEncryptionOrphan(at:)` first, which refuses. A zero-length file is
    /// refused too because SQLite treats it as a fresh empty database, so opening it
    /// would create a new estate at the canonical path and strand the aside's data.
    public static func detectEstateFileState(at url: URL) -> EstateFileState {
        // The entry at the path itself, links not followed. An lstat failure is
        // `.absent` only for ENOENT; any other errno means an entry may be there
        // that cannot be inspected, so it is `.ciphertext` (C-2, I-3).
        var atPath = stat()
        guard lstat(url.path, &atPath) == 0 else {
            // errno is read straight after the failing call: any later call
            // may overwrite it.
            return errno == ENOENT ? .absent : .ciphertext
        }
        let kind = atPath.st_mode & S_IFMT

        // A real directory at the estate path is not a plaintext database, and
        // must not be reported as one.
        if kind == S_IFDIR { return .absent }

        // A FIFO, socket or device at the path is ciphertext and is never
        // opened: opening a FIFO for reading can block until a writer appears.
        guard kind == S_IFREG || kind == S_IFLNK else { return .ciphertext }

        // Links are followed for the read, so a link to a plaintext database
        // reads as plaintext. A dangling link fails here and is ciphertext.
        // `O_NOCTTY` (R-67) stops a link to a terminal from making that terminal
        // this process's controlling terminal. The `fstat` gate below refuses the
        // terminal before any read.
        let fd = open(url.path, estateHeaderOpenFlags)
        guard fd >= 0 else {
            // The file exists but cannot be opened for reading. It is certainly
            // not a readable plaintext estate, and reporting .absent would tell
            // a caller to create one over the top of it.
            return .ciphertext
        }
        defer { _ = close(fd) }

        // fstat before any read: a descriptor that is not a regular file (a
        // link to a FIFO, a directory, or a device) is ciphertext, and its
        // bytes are never taken as a header.
        var opened = stat()
        guard fstat(fd, &opened) == 0, opened.st_mode & S_IFMT == S_IFREG else {
            return .ciphertext
        }

        guard let head = readHead(fd, count: plaintextSQLiteMagic.count) else {
            return .ciphertext
        }

        // Zero bytes read: empty only for a zero-length regular file with one
        // link, at the path itself, opened as that same file, with no live
        // sibling.
        if head.isEmpty {
            return isEmptyRegularFile(atPath: atPath, opened: opened)
                && siblingsHoldNothing(url) ? .empty : .ciphertext
        }

        // A file of 1 to 15 bytes cannot be a valid plaintext SQLite database.
        // It holds bytes, which may be the start of an estate, so it is
        // treated as ciphertext, never as absent or empty: a caller never
        // overwrites a partial file it does not understand (C-2).
        guard head.count == plaintextSQLiteMagic.count else {
            return .ciphertext
        }

        return head == plaintextSQLiteMagic ? .plaintext : .ciphertext
    }

    /// Read up to `count` bytes from `fd`, looping over short reads until
    /// `count` bytes are held or the file ends. Fewer bytes come back only at
    /// end of file. Returns nil on a read error. The loop is written out so a
    /// short read is never taken for the end of the file. `EINTR` retries.
    private static func readHead(_ fd: Int32, count: Int) -> [UInt8]? {
        var head = [UInt8](repeating: 0, count: count)
        var filled = 0
        while filled < count {
            let n = head.withUnsafeMutableBytes { buffer in
                read(fd, buffer.baseAddress! + filled, count - filled)
            }
            if n < 0 {
                if errno == EINTR { continue }
                return nil
            }
            if n == 0 { break }
            filled += n
        }
        return Array(head.prefix(filled))
    }
}
