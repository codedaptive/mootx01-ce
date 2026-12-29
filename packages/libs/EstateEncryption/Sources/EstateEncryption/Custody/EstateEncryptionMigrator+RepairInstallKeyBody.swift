import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// The body of `repairInstallKey(_:inDirectory:backup:)`, with the publish step
    /// passed in. The public function passes rename(2) over the key path. `publish`
    /// receives the staged temp and the key path, and returns 0 or an errno; a
    /// non-zero result is `installKeyUnavailable` with `repair: <os text>`. Any
    /// failure after the temp is created, up to and including publish, makes a
    /// best-effort unlink of the temp; an unlink that fails is ignored. At the final
    /// check an occupied entry is `installKeyPathOccupied`, and an absent one is
    /// `installKeyUnavailable` with the detail `the key file changed during repair`;
    /// an `lstat` failure there is the `repair:` form. A directory-sync failure after
    /// publish is not unlinked, because the key is already installed.
    ///
    /// `fill` and `publish` are the seams the tests use, as `writeBackupRecordFile`
    /// has them: `fill(fd, key)` stages the temp (owns `fd` and closes it, the
    /// close result observed; production takes `fillTemp`), and a non-zero result
    /// is `installKeyUnavailable` with `repair: <os text>`, the temp unlinked and
    /// nothing published; `publish` forces a failure after the temp is staged.
    /// Both seams are internal; the public signature is unchanged.
    static func repairInstallKey(
        _ key: Data, inDirectory directory: URL, backup: InstallKeyBackup,
        fill: (Int32, Data) -> Int32 = { fillTemp($0, $1) },
        publish: (String, String) -> Int32
    ) throws -> InstallKeyRepair {
        let url = installKeyURL(inDirectory: directory)
        let kind = try classifyKeyPath(url)
        if case .occupied(let occupant) = kind {
            throw MigrationError.installKeyPathOccupied(path: url.path, kind: occupant)
        }
        let record = try readBackupRecord(for: directory, backup: backup)
        guard case .key(let backupKey) = record.state else {
            throw MigrationError.installKeyUnavailable(
                path: record.url.path, detail: record.state.phrase)
        }
        guard backupKey == key else {
            throw MigrationError.installKeyBackupMismatch(
                path: url.path, backup: record.url.path)
        }

        switch kind {
        case .occupied(let occupant):
            // Handled before reading the backup; keep the switch exhaustive.
            throw MigrationError.installKeyPathOccupied(path: url.path, kind: occupant)
        case .absent:
            try createKeyFile(backupKey, inDirectory: directory)
            return .recreated
        case .regular:
            switch readKeyFile(url) {
            case .key(let fileKey):
                guard fileKey == backupKey else {
                    throw MigrationError.installKeyBackupMismatch(
                        path: url.path, backup: record.url.path)
                }
                return .unchanged
            case .unreadable(let phrase):
                // R-237: a file that cannot be read may hold a valid key that
                // differs from the backup. Refuse before anything is staged.
                throw MigrationError.installKeyUnavailable(path: url.path, detail: phrase)
            case .wrongLength:
                break
            }
        }

        let tempPath = directory.appendingPathComponent(
            ".db.key.repair-\(randomHex16())").path
        let fd = open(tempPath, O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW | O_CLOEXEC, 0o600)
        guard fd >= 0 else {
            throw MigrationError.installKeyUnavailable(
                path: url.path, detail: "repair: \(osErrorText(code: errno))")
        }
        do {
            // Owns and closes fd, including on a mode, write, sync or close failure.
            let code = fill(fd, backupKey)
            guard code == 0 else {
                throw MigrationError.installKeyUnavailable(
                    path: url.path, detail: "repair: \(osErrorText(code: code))")
            }
            // This check is not a lock: a later concurrent entry change can race
            // with rename, which replaces the entry without following a link.
            switch lstatKind(url) {
            case .failure(let error):
                throw MigrationError.installKeyUnavailable(
                    path: url.path, detail: "repair: \(osErrorText(error))")
            case .success(.absent):
                throw MigrationError.installKeyUnavailable(
                    path: url.path, detail: "the key file changed during repair")
            case .success(.occupied(let occupant)):
                throw MigrationError.installKeyPathOccupied(path: url.path, kind: occupant)
            case .success(.regular):
                break
            }
            let published = publish(tempPath, url.path)
            guard published == 0 else {
                throw MigrationError.installKeyUnavailable(
                    path: url.path, detail: "repair: \(osErrorText(code: published))")
            }
        } catch {
            _ = unlink(tempPath)
            throw error
        }
        // Rename consumed the temp name; a sync failure must not remove db.key.
        let code = syncFolder(directory)
        guard code == 0 else {
            throw MigrationError.installKeyUnavailable(
                path: url.path, detail: "repair: \(osErrorText(code: code))")
        }
        return .replaced
    }
}
#endif
