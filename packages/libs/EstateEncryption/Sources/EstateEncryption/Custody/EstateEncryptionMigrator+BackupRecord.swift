import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// The state of the backup record for one key directory.
    enum BackupRecordState {
        case absent
        case key(Data)
        /// Present but not usable for this directory: it cannot be inspected
        /// or read, is not a regular file, is too short, or was written for
        /// another directory whose path hashes the same. The string is the
        /// record entry of the phrase table.
        case unusable(String)

        /// The backup half of a K-7 detail. A usable record (`.key`) never
        /// reaches K-7 (it is used); it reads as absent.
        var phrase: String {
            switch self {
            case .unusable(let phrase): return phrase
            case .absent, .key: return InstallKeyPhrase.recordAbsent
            }
        }
    }

    struct BackupRecord {
        let url: URL
        let state: BackupRecordState
    }

    /// Locate and read the backup record for `directory` without creating
    /// anything. An absent backup folder means an absent record. A present
    /// folder reachable by group or other is refused loudly.
    static func readBackupRecord(
        for directory: URL, backup: InstallKeyBackup
    ) throws -> BackupRecord {
        let folder = backup.folder
        let recordURL = folder.appendingPathComponent(
            installKeyBackupRecordName(forDirectory: directory))
        guard try checkBackupFolder(folder) else {
            return BackupRecord(url: recordURL, state: .absent)
        }
        // A record that cannot even be inspected (lstat fails for a reason
        // other than ENOENT) is unusable, like one that cannot be read: loud
        // with a good key, no backup with a bad one.
        switch lstatKind(recordURL) {
        case .failure(let error):
            return BackupRecord(
                url: recordURL,
                state: .unusable(InstallKeyPhrase.recordUninspectable(osErrorText(error))))
        case .success(.absent):
            return BackupRecord(url: recordURL, state: .absent)
        case .success(.occupied):
            return BackupRecord(url: recordURL, state: .unusable(InstallKeyPhrase.recordNotRegular))
        case .success(.regular):
            break
        }
        let bytes: Data
        do {
            bytes = try readNoFollow(recordURL)
        } catch {
            return BackupRecord(
                url: recordURL,
                state: .unusable(InstallKeyPhrase.recordUnreadable(osErrorText(error))))
        }
        // Record layout: the 32 key bytes, then the key directory's path in
        // UTF-8. The path is what makes an FNV collision harmless.
        guard bytes.count >= installKeyByteCount else {
            return BackupRecord(
                url: recordURL, state: .unusable(InstallKeyPhrase.recordShort(bytes.count)))
        }
        let pathBytes = bytes.dropFirst(installKeyByteCount)
        guard Array(pathBytes) == Array(installKeyBackupDirectoryPath(directory).utf8) else {
            return BackupRecord(url: recordURL, state: .unusable(InstallKeyPhrase.recordForeign))
        }
        return BackupRecord(url: recordURL, state: .key(Data(bytes.prefix(installKeyByteCount))))
    }
}
#endif
