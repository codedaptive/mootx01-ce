import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// Validate an existing backup folder. Returns false when it is absent.
    /// Throws `installKeyUnavailable` when it is not a directory or has any
    /// group/other permission bit: a key backup others can reach is not a
    /// backup the library will use or extend.
    static func checkBackupFolder(_ folder: URL) throws -> Bool {
        var info = stat()
        guard lstat(folder.path, &info) == 0 else {
            let code = errno
            if code == ENOENT { return false }
            throw MigrationError.installKeyUnavailable(
                path: folder.path,
                detail: "cannot inspect the key backup folder: \(osErrorText(code: code))")
        }
        guard info.st_mode & S_IFMT == S_IFDIR else {
            throw MigrationError.installKeyUnavailable(
                path: folder.path,
                detail: "the key backup location is not a directory (links are not followed); "
                    + "move it aside, or replace it with a folder only you can reach "
                    + "(`chmod 700 \(folder.path)`), and start again")
        }
        // 0o077: every group and other permission bit.
        let mode = info.st_mode & 0o777
        // `chmod 700` in the fix-it below is the mode the folder must end up with.
        guard mode & 0o077 == 0 else {
            // Three octal digits, zero-padded.
            let octal = String(mode, radix: 8)
            let padded = String(repeating: "0", count: max(0, 3 - octal.count)) + octal
            throw MigrationError.installKeyUnavailable(
                path: folder.path,
                detail: "the key backup folder has mode \(padded) and other users can reach it; "
                    + "run `chmod 700 \(folder.path)` and start again")
        }
        return true
    }

    static func ensureBackupFolder(
        _ backup: InstallKeyBackup,
        makeDirectory: (String, mode_t) -> Int32 = { mkdir($0, $1) == 0 ? 0 : errno }
    ) throws -> URL {
        let folder = backup.folder
        if try checkBackupFolder(folder) { return folder }
        do {
            try FileManager.default.createDirectory(
                at: folder.deletingLastPathComponent(), withIntermediateDirectories: true)
        } catch {
            throw MigrationError.installKeyUnavailable(
                path: folder.path,
                detail: "create the parent of the key backup folder: \(osErrorText(error))")
        }
        let code = makeDirectory(folder.path, 0o700)
        if code == EEXIST, try checkBackupFolder(folder) { return folder }
        guard code == 0 else {
            throw MigrationError.installKeyUnavailable(
                path: folder.path,
                detail: "create the key backup folder: \(osErrorText(code: code))")
        }
        guard chmod(folder.path, 0o700) == 0 else {
            throw MigrationError.installKeyUnavailable(
                path: folder.path,
                detail: "chmod 700 the key backup folder: \(osErrorText(code: errno))")
        }
        return folder
    }
}
#endif
