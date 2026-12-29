import Foundation

extension EstateEncryptionMigrator {
    /// `.empty`'s file test (R-38, R-46, R-55). It guarantees that the opened
    /// file is the inode `lstat` saw (device and inode match), that both records
    /// show a regular file of length zero, and that both show exactly one link
    /// (`st_nlink == 1`). It does not guarantee that the path still names that
    /// inode at `open`: the file can be renamed aside and a link to it placed at
    /// the path, with the aside name then removed, between the two calls, and
    /// this test still holds. That window is the link-race residual in SPEC
    /// § 12. Both records are checked because a link added between `lstat` and
    /// `fstat` shows only on the `fstat` record (the device and inode match ties
    /// the two to one inode), so neither link-count check is redundant. A hard
    /// link is another name for the same inode, so a key written into it would
    /// also appear at the other path; a file with a second name is `.ciphertext`
    /// at both names.
    static func isEmptyRegularFile(atPath: stat, opened: stat) -> Bool {
        atPath.st_mode & S_IFMT == S_IFREG && atPath.st_size == 0
            && opened.st_mode & S_IFMT == S_IFREG && opened.st_size == 0
            && atPath.st_dev == opened.st_dev && atPath.st_ino == opened.st_ino
            && atPath.st_nlink == 1 && opened.st_nlink == 1
    }

    /// C-3, R-55: SQLite reads `<path>-wal` or `<path>-journal` when it opens
    /// `<path>`, and may replay or discard what is there, so a zero-length
    /// estate with a sibling holding data is not a new database. Each sibling
    /// must be absent, or a regular file of length zero with one link, by
    /// `lstat`. A link, a directory, any other entry, or an `lstat` failure
    /// other than ENOENT fails the test. The link count matters because
    /// another name for the sibling's inode could write bytes into it.
    static func siblingsHoldNothing(_ url: URL) -> Bool {
        ["-wal", "-journal"].allSatisfy { suffix in
            var info = stat()
            guard lstat(url.path + suffix, &info) == 0 else { return errno == ENOENT }
            return info.st_mode & S_IFMT == S_IFREG && info.st_size == 0 && info.st_nlink == 1
        }
    }
}
