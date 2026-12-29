// SQLiteStorage+RefuseZeroLengthMainBesideWALWithData.swift
//
// The admission's refusal of a zero-length main file beside a `-wal` that is not empty.

import Foundation
import PersistenceKit

extension SQLiteStorage {

    /// Refuses, with `backendUnavailable`, a zero-length regular main file at `url`
    /// beside a `-wal` that is not empty, from `lstat` alone (no descriptor, no
    /// SQL). "Not empty" is anything but absent or a zero-length regular file with
    /// one link (`walHoldsNothingByLstat`, the rule of the Empty identity and of
    /// the Rust twin's `zero_length_main_beside_wal_data`): a `-wal` of non-zero
    /// length can hold committed transactions the main file lacks, and a symbolic
    /// link or a second hard link reaches a file whose content `lstat` does not
    /// show. On its first read of a database of zero pages SQLite deletes the
    /// `-wal` (sqlite3.c `pagerOpenWalIfPresent`, `nPage == 0`), whatever
    /// `query_only` says, so the admission must not read such a file at all.
    static func refuseZeroLengthMainBesideWALWithData(_ url: URL) throws {
        var main = stat()
        guard lstat(url.path, &main) == 0, (main.st_mode & S_IFMT) == S_IFREG, main.st_size == 0,
              !walHoldsNothingByLstat(url)
        else { return }
        throw StorageError.backendUnavailable(
            reason: "estate at \(url.path) has a zero-length main file beside a -wal that is not empty: "
                + "the -wal can hold committed transactions the main file lacks, and SQLite deletes the -wal "
                + "of a zero-page database on its first read. The admission open does not open it; "
                + "nothing was changed.")
    }
}
