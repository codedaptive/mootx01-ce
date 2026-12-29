import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// Write the backup record for `directory`: key bytes then the directory
    /// path, published by `writeBackupRecordFile`. The outcome maps to errors:
    ///
    /// - `.written`: returns.
    /// - `.exists`: an entry of any kind already holds the record name (or all
    ///   eight temp names were taken). The entry is kept as it was, never
    ///   overwritten, and the write is `installKeyExists` naming the record.
    /// - `.noAtomicPublish(e)`: the folder can hold neither a hard link nor a
    ///   no-replace rename. `installKeyUnavailable` at the record path, detail
    ///   `InstallKeyPhrase.backupLinksUnsupported(<os text of e>)`.
    /// - `.failed(e)`: `installKeyUnavailable` at the record path, detail
    ///   `write the key backup: <os text of e>`.
    ///
    /// A failure before the publish leaves nothing new at the record name, and
    /// `.exists` from the link or the rename leaves the entry already there
    /// exactly as it was. A failure after
    /// the publish (the temp's unlink or the folder fsync) is `.failed` with the
    /// complete new record in place. `fill`, `publish`, `renameNoReplace` and
    /// `tempSuffix` are passed through to `writeBackupRecordFile`; production
    /// takes the defaults.
    static func writeBackupRecord(
        _ key: Data, for directory: URL, backup: InstallKeyBackup,
        fill: (Int32, Data) -> Int32 = { fillTemp($0, $1) },
        publish: (String, String) -> Int32 = linkNoReplace,
        renameNoReplace: (String, String) -> Int32 = renameExclusive,
        tempSuffix: () -> String = { randomHex16() }
    ) throws {
        let folder = try ensureBackupFolder(backup)
        let recordName = installKeyBackupRecordName(forDirectory: directory)
        var contents = key
        contents.append(contentsOf: Array(installKeyBackupDirectoryPath(directory).utf8))
        let outcome = writeBackupRecordFile(
            contents, inFolder: folder, recordName: recordName,
            fill: fill, publish: publish, renameNoReplace: renameNoReplace,
            tempSuffix: tempSuffix)
        let recordURL = folder.appendingPathComponent(recordName)
        switch outcome {
        case .written:
            return
        case .exists:
            throw MigrationError.installKeyExists(path: recordURL.path)
        case .noAtomicPublish(let code):
            throw MigrationError.installKeyUnavailable(
                path: recordURL.path,
                detail: InstallKeyPhrase.backupLinksUnsupported(osErrorText(code: code)))
        case .failed(let code):
            throw MigrationError.installKeyUnavailable(
                path: recordURL.path, detail: "write the key backup: \(osErrorText(code: code))")
        }
    }
}
#endif
