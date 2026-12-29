import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// Create the FIRST install key for `directory`: 32 CSPRNG bytes, written
    /// to the key file atomically (0600 temp, then a no-replace link, no
    /// fallback: a key directory that cannot hold a hard link refuses with
    /// `installKeyUnavailable`; see `createKeyFile`) and then published as
    /// the backup record (0600 temp, then a no-replace link, or a no-replace
    /// rename where links are unsupported, and a refusal where neither is; see
    /// `writeBackupRecordFile`).
    ///
    /// Only the installer / first-encryption path calls this (K-4). The checks
    /// run in this order. A refusal at steps 1-3 writes nothing (SPEC § 8.6);
    /// step 4 says what each of its failures leaves, and a backup-record refusal
    /// there leaves the key file in place:
    ///
    /// 1. The key path is classified. A regular file is `installKeyExists`; a
    ///    link, directory or other entry is `installKeyPathOccupied`.
    /// 2. An existing backup folder is validated (`installKeyUnavailable` when
    ///    other users can reach it), then its record is looked up: any entry at
    ///    the record name is `installKeyExists` naming the record. An absent
    ///    folder holds no record and is not created for this lookup.
    /// 3. The key directory is scanned for an encrypted estate (R-78): an
    ///    `estate.json` manifest recording `"encryption": "encrypted"`, or a
    ///    `*.sqlite` estate database that classifies `.ciphertext`, is
    ///    `installKeyMissingForEncryptedEstate`. Other entries do not block. A
    ///    listing or a manifest read that fails is `installKeyUnavailable`. A
    ///    key made beside an estate it cannot open would strand that estate, so
    ///    none is made.
    /// 4. The backup folder is created 0700 if absent and checked, so a folder
    ///    that cannot be made or that others can reach leaves no key file. Then a
    ///    key is generated, the key file is written, and the backup record is
    ///    written. A record write that fails or refuses after the key file (any
    ///    `writeBackupRecord` error, the no-atomic-publish refusal included)
    ///    leaves the key file in place. A failure before the publish that leaves
    ///    the record name absent (staging, a close error included; a link or
    ///    rename errno other than EEXIST; all eight temp names taken; the
    ///    refusal) leaves no record: every later `loadInstallKey` retries the
    ///    record write and reports its failure as `installKeyUnavailable` until
    ///    the folder can hold the record. EEXIST at the link or the rename is
    ///    `installKeyExists`: the entry found there (another writer's record) is
    ///    kept untouched, and a later load reads it like any record, returning
    ///    the key file when it holds this key and otherwise reporting the
    ///    mismatch or the unusable record. A failure after the publish (the
    ///    temp's unlink or the folder fsync) leaves the complete record, which
    ///    later loads confirm.
    @discardableResult
    public static func createInstallKey(
        inDirectory directory: URL, backup: InstallKeyBackup
    ) throws -> Data {
        let url = installKeyURL(inDirectory: directory)
        switch try classifyKeyPath(url) {
        case .occupied(let kind):
            throw MigrationError.installKeyPathOccupied(path: url.path, kind: kind)
        case .regular:
            throw MigrationError.installKeyExists(path: url.path)
        case .absent:
            break
        }
        let recordURL = backup.folder
            .appendingPathComponent(installKeyBackupRecordName(forDirectory: directory))
        if try checkBackupFolder(backup.folder), try entryExists(recordURL) {
            throw MigrationError.installKeyExists(path: recordURL.path)
        }
        if let estate = try encryptedEstate(in: directory) {
            throw MigrationError.installKeyMissingForEncryptedEstate(
                path: url.path, backup: recordURL.path, estate: estate)
        }
        // The backup folder is created and checked before the key file, so a
        // folder that cannot be made or that others can reach leaves no key file.
        _ = try ensureBackupFolder(backup)

        let key = generateInstallKey()
        try createKeyFile(key, inDirectory: directory)
        try writeBackupRecord(key, for: directory, backup: backup)
        return key
    }
}
#endif
