import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    static func removeCheckedRecord(
        _ record: BackupRecord, temps: [String], backup: InstallKeyBackup
    ) throws {
        if case .key = record.state, let code = unlinkErrno(record.url) {
            throw MigrationError.installKeyUnavailable(
                path: record.url.path, detail: "remove the key backup: \(osErrorText(code: code))")
        }
        try unlinkBackupTemps(temps, in: backup.folder, recordPath: record.url.path)
    }

    private static func unlinkBackupTemps(
        _ names: [String], in folder: URL, recordPath: String
    ) throws {
        for name in names {
            if let code = unlinkErrno(folder.appendingPathComponent(name)) {
                throw MigrationError.installKeyUnavailable(
                    path: recordPath, detail: "remove the key backup: \(osErrorText(code: code))")
            }
        }
    }
}
#endif
