// SQLiteStorage+WALHoldsNothingByLstat.swift
//
// The `-wal` rule of the Empty identity and the zero-length-main refusal, by `lstat`.

import Foundation

extension SQLiteStorage {

    /// Whether the `-wal` beside `url` is absent (`lstat` fails with `ENOENT`) or
    /// a zero-length regular file with one link, from its `lstat` record. A
    /// symbolic link, a second hard link, any other file type and any other
    /// `lstat` failure hold something as far as this reads. The one `-wal` rule of
    /// both the Empty identity (`hasEmptyIdentityByLstat`) and the zero-length-main
    /// refusal (`refuseZeroLengthMainBesideWALWithData`); the Rust twin is
    /// `wal_holds_nothing`.
    static func walHoldsNothingByLstat(_ url: URL) -> Bool {
        let walPath = url.path + "-wal"
        var info = stat()
        if lstat(walPath, &info) != 0 { return errno == ENOENT }
        return isEmptySingleLinkRegularFile(walPath)
    }

    /// Whether `path` is a regular file of length zero with one hard link, from its
    /// `lstat` record (the Rust twin's `is_empty_regular`).
    static func isEmptySingleLinkRegularFile(_ path: String) -> Bool {
        var info = stat()
        return lstat(path, &info) == 0 && (info.st_mode & S_IFMT) == S_IFREG
            && info.st_size == 0 && info.st_nlink == 1
    }
}
