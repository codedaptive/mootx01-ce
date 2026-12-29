import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    public static func removeInstallKey(
        inDirectory directory: URL, backup: InstallKeyBackup
    ) throws {
        let url = installKeyURL(inDirectory: directory)
        let kind = try classifyKeyPath(url)
        if case .occupied(let occupant) = kind {
            throw MigrationError.installKeyPathOccupied(path: url.path, kind: occupant)
        }
        if let entry = try firstEntryOtherThanKey(in: directory) {
            throw MigrationError.installKeyDirectoryInUse(path: url.path, entry: entry)
        }
        let (record, temps) = try checkRecordRemoval(for: directory, backup: backup)
        if kind == .regular, let code = unlinkErrno(url) {
            throw MigrationError.installKeyUnavailable(
                path: url.path, detail: "remove the key file: \(osErrorText(code: code))")
        }
        try removeCheckedRecord(record, temps: temps, backup: backup)
    }
}
#endif
