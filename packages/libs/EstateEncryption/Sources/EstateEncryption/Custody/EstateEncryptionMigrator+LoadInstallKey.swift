import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// Load the install key for `directory`. Never creates a first key (K-4).
    ///
    /// The key path is classified with `lstat` and never followed:
    ///
    /// | key path                        | backup          | result |
    /// |---------------------------------|-----------------|--------|
    /// | link / directory / other        | any             | `installKeyPathOccupied`, nothing written |
    /// | regular, readable, 32 bytes     | absent          | backup written, `.keyFile` |
    /// | regular, readable, 32 bytes     | same bytes      | `.keyFile` |
    /// | regular, readable, 32 bytes     | different bytes | `installKeyBackupMismatch`, nothing written |
    /// | regular, unreadable / bad length| good            | backup key, `.restoredFromBackup`, file untouched |
    /// | absent                          | good            | file recreated (`createKeyFile`: 0600 temp, no-replace link, no fallback; a folder that cannot hold a hard link refuses with `installKeyUnavailable`), `.recreatedFromBackup` |
    /// | unreadable / bad length / absent| absent / unusable | `installKeyUnrecoverable` (fix-it) |
    ///
    /// A backup folder that is a link, is not a directory, or is reachable by
    /// group or other is a loud `installKeyUnavailable` on every row, checked
    /// before the key file is read. A good key file with a backup record that
    /// cannot be used (cannot be inspected or read, is not a regular file, or
    /// belongs to another directory) is a loud `installKeyUnavailable` naming
    /// the record: the backup is never silently ignored or overwritten.
    public static func loadInstallKey(
        inDirectory directory: URL, backup: InstallKeyBackup
    ) throws -> LoadedInstallKey {
        let url = installKeyURL(inDirectory: directory)
        // The key path is classified BEFORE the backup is touched: K-3 makes
        // an occupied path a failure whatever the backup holds, so a backup
        // problem must never mask it.
        let kind = try classifyKeyPath(url)
        if case .occupied(let occupant) = kind {
            throw MigrationError.installKeyPathOccupied(path: url.path, kind: occupant)
        }
        let record = try readBackupRecord(for: directory, backup: backup)

        switch kind {
        case .occupied(let occupant):
            // Unreachable: handled above. Kept so the switch stays exhaustive
            // without a default that could swallow a future case.
            throw MigrationError.installKeyPathOccupied(path: url.path, kind: occupant)

        case .regular:
            switch readKeyFile(url) {
            case .key(let key):
                switch record.state {
                case .absent:
                    do {
                        try writeBackupRecord(key, for: directory, backup: backup)
                    } catch MigrationError.installKeyExists(let path) {
                        // A record that appeared after it was read as absent
                        // (a concurrent writer) is never overwritten; a load
                        // reports it as an unusable backup. All eight temp
                        // names taken is the same `installKeyExists` and is
                        // caught here too, with this detail, although nothing
                        // is then at the record name.
                        throw MigrationError.installKeyUnavailable(
                            path: path,
                            detail: "a backup record appeared while the key was being backed up; "
                                + "it is never overwritten")
                    }
                    return LoadedInstallKey(key: key, source: .keyFile)
                case .key(let backupKey) where backupKey == key:
                    return LoadedInstallKey(key: key, source: .keyFile)
                case .key:
                    throw MigrationError.installKeyBackupMismatch(
                        path: url.path, backup: record.url.path)
                case .unusable(let phrase):
                    // The key is good but the record cannot be confirmed and
                    // must not be overwritten: a record is only ever published as
                    // a new entry (`writeBackupRecordFile`), never replaced. Loud,
                    // so the user resolves it rather than running unbacked.
                    throw MigrationError.installKeyUnavailable(
                        path: record.url.path, detail: phrase)
                }
            case .unreadable(let phrase), .wrongLength(let phrase):
                guard case .key(let backupKey) = record.state else {
                    // Detail shape: "<key-file phrase>; <backup phrase>".
                    throw MigrationError.installKeyUnrecoverable(
                        path: url.path, backup: record.url.path,
                        detail: "\(phrase); \(record.state.phrase)")
                }
                // K-2: the unreadable file is left exactly as found.
                return LoadedInstallKey(key: backupKey, source: .restoredFromBackup)
            }

        case .absent:
            guard case .key(let backupKey) = record.state else {
                throw MigrationError.installKeyUnrecoverable(
                    path: url.path, backup: record.url.path,
                    detail: "\(InstallKeyPhrase.keyFileAbsent); \(record.state.phrase)")
            }
            try createKeyFile(backupKey, inDirectory: directory)
            return LoadedInstallKey(key: backupKey, source: .recreatedFromBackup)
        }
    }
}
#endif
