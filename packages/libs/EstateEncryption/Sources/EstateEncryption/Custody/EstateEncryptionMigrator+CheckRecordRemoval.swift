import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    static func checkRecordRemoval(
        for directory: URL, backup: InstallKeyBackup
    ) throws -> (record: BackupRecord, temps: [String]) {
        let record = try readBackupRecord(for: directory, backup: backup)
        if case .unusable(let phrase) = record.state, phrase != InstallKeyPhrase.recordForeign {
            throw MigrationError.installKeyUnavailable(path: record.url.path, detail: phrase)
        }
        let temps = try listBackupTempNames(
            in: backup.folder,
            recordName: installKeyBackupRecordName(forDirectory: directory),
            recordPath: record.url.path)
        return (record, temps)
    }
}
#endif
