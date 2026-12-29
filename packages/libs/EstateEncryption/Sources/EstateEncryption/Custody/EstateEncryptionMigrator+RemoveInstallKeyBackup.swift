import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    public static func removeInstallKeyBackup(
        inDirectory directory: URL, backup: InstallKeyBackup
    ) throws {
        let (record, temps) = try checkRecordRemoval(for: directory, backup: backup)
        try removeCheckedRecord(record, temps: temps, backup: backup)
    }
}
#endif
