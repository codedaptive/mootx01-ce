import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    public static func moveInstallKeyBackup(
        fromDirectory from: URL, toDirectory to: URL, backup: InstallKeyBackup
    ) throws {
        guard installKeyBackupDirectoryPath(from) != installKeyBackupDirectoryPath(to) else { return }
        let (fromRecord, fromTemps) = try checkRecordRemoval(for: from, backup: backup)
        let key: Data
        switch fromRecord.state {
        case .absent:
            try removeCheckedRecord(fromRecord, temps: fromTemps, backup: backup)
            return
        case .unusable(let phrase):
            throw MigrationError.installKeyUnavailable(path: fromRecord.url.path, detail: phrase)
        case .key(let fromKey):
            key = fromKey
        }
        let toRecord = try readBackupRecord(for: to, backup: backup)
        switch toRecord.state {
        case .absent:
            try writeBackupRecord(key, for: to, backup: backup)
        case .key(key):
            break
        case .key:
            throw MigrationError.installKeyExists(path: toRecord.url.path)
        case .unusable(let phrase):
            throw MigrationError.installKeyUnavailable(path: toRecord.url.path, detail: phrase)
        }
        try removeCheckedRecord(fromRecord, temps: fromTemps, backup: backup)
    }
}
#endif
