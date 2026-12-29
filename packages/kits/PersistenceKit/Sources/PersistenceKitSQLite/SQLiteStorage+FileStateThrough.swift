// SQLiteStorage+FileStateThrough.swift
//
// The admission's classification for the key decision, through the connection's own descriptor.

import Foundation
import EstateEncryption

extension SQLiteStorage {

    /// The state the admission decides the key for, with no descriptor of its own
    /// on the file: `lstat` records, and the length and header read through
    /// `connection`'s descriptor (`SQLiteConnection.mainFileHead()`). The classes
    /// of `EstateEncryptionMigrator.detectEstateFileState`, by the same rules but one:
    ///
    /// - Nothing at the path is `.absent`, and so is a directory. Any other `lstat`
    ///   failure, and anything but a regular file, is `.ciphertext`.
    /// - A zero-length file is `.empty` when it has one link and its `-wal` is
    ///   absent or a zero-length regular file with one link
    ///   (`hasEmptyIdentityByLstat`); otherwise `.ciphertext`. Unlike
    ///   `detectEstateFileState`, the `-journal` is not consulted: beside a
    ///   zero-length file SQLite never treats a journal as hot, and a writer
    ///   (in this process or another) can have a non-empty `-journal` there while
    ///   its transaction is open and the main file is still zero bytes. Read as `.ciphertext`, that
    ///   file would make an admission without a configured key refuse for want of
    ///   a key instead of waiting on the lock. Classified `.empty`, it waits, and
    ///   the shared-lock classification then sees the created estate and restarts
    ///   the admission.
    /// - Sixteen or more bytes are `.plaintext` when they start with the SQLite
    ///   magic; anything else (1 to 15 bytes, no magic, a failed read) is
    ///   `.ciphertext`.
    ///
    /// The answer is unlocked, as `detectEstateFileState`'s is; the classification
    /// under the shared lock is what the admission reports.
    static func fileStateThrough(
        _ connection: SQLiteConnection, url: URL
    ) -> EstateEncryptionMigrator.EstateFileState {
        var info = stat()
        guard lstat(url.path, &info) == 0 else {
            return errno == ENOENT ? .absent : .ciphertext
        }
        let kind = info.st_mode & S_IFMT
        if kind == S_IFDIR { return .absent }
        guard kind == S_IFREG, let (size, head) = connection.mainFileHead() else { return .ciphertext }
        if size == 0 { return hasEmptyIdentityByLstat(url) ? .empty : .ciphertext }
        return head == EstateEncryptionMigrator.plaintextSQLiteMagic ? .plaintext : .ciphertext
    }

    /// Whether the estate file at `url` still has EstateEncryption's Empty identity
    /// as far as `lstat` records show it: a zero-length regular file with one link,
    /// and a `-wal` that is absent or a zero-length regular file with one link.
    ///
    /// It opens no descriptor on the main file: another connection in this process
    /// may hold a lock, and closing any other descriptor on the main file drops
    /// every POSIX lock this process holds on it, letting another process write.
    ///
    /// The `-journal` is not consulted, so this is EstateEncryption's Empty identity
    /// less its journal rule. SQLite deletes a stale journal beside a zero-page
    /// database when it takes the lock. A writer can also have a non-empty journal
    /// beside a main file that is still zero bytes; classifying that as ciphertext
    /// would refuse an unkeyed admission instead of waiting on the writer's lock.
    /// Admission pairs this check with the connection's own catalog read.
    private static func hasEmptyIdentityByLstat(_ url: URL) -> Bool {
        isEmptySingleLinkRegularFile(url.path) && walHoldsNothingByLstat(url)
    }
}
