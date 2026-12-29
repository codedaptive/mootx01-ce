import Foundation
import Synchronization

extension VaultExportManifest {
    /// Serializes merges inside this process; `flock` on the lock file serializes
    /// them across processes.
    private static let mergeLock = Mutex(())

    /// The manifest at `vaultURL/.moot/export-manifest.json`, or `nil` when there
    /// is none. Throws `VaultKitError.adapterError` when `.moot` is not a directory
    /// inside the vault after symlink resolution, when the manifest path is a
    /// symbolic link (live or broken) or not a regular file, or when it does not decode.
    public static func read(vaultURL: URL) throws -> VaultExportManifest? {
        let moot = vaultURL.appendingPathComponent(".moot", isDirectory: true)
        guard try lstatMode(moot) != nil else { return nil }
        try ensureContainedDirectory(moot, under: vaultURL)
        return try existingBytes(at: moot.appendingPathComponent("export-manifest.json")).map(decode)
    }

    /// Apply `stamps` to the vault's manifest on disk, as `merging(_:stampedAt:)` does,
    /// and return the manifest written.
    ///
    /// Creates `.moot` when absent and refuses one that resolves outside the vault.
    /// An in-process lock and `flock(LOCK_EX)` on `.moot/export-manifest.json.lock`
    /// are held across the read, the merge and the write. A symbolic link at the
    /// manifest path, an existing manifest that does not decode, or one newer than
    /// `schemaVersion` throws and leaves the file untouched. The new bytes go to a
    /// fresh temporary file in `.moot`, are fsynced, then renamed over the manifest.
    /// Every failure is `VaultKitError.adapterError`.
    @discardableResult
    public static func merge(
        _ stamps: [String: VaultExportManifestEntry], stampedAt: Date, vaultURL: URL
    ) throws -> VaultExportManifest {
        let moot = vaultURL.appendingPathComponent(".moot", isDirectory: true)
        if mkdir(moot.path, 0o755) != 0, errno != EEXIST { throw posixError("Cannot create .moot") }
        try ensureContainedDirectory(moot, under: vaultURL)
        let manifestURL = moot.appendingPathComponent("export-manifest.json")
        return try mergeLock.withLock { _ in
            let lockFD = open(moot.appendingPathComponent("export-manifest.json.lock").path,
                              O_RDWR | O_CREAT | O_NOFOLLOW | O_CLOEXEC, 0o600)
            guard lockFD >= 0 else { throw posixError("Cannot open the export manifest lock") }
            defer { close(lockFD) }
            guard flock(lockFD, LOCK_EX) == 0 else { throw posixError("Cannot lock the export manifest") }
            let merged = try mergeBase(existingBytes(at: manifestURL)).merging(stamps, stampedAt: stampedAt)
            try replace(manifestURL, with: merged.encoded(), in: moot)
            return merged
        }
    }

    /// The `lstat` file type bits at `url`, or `nil` when nothing is there.
    private static func lstatMode(_ url: URL) throws -> mode_t? {
        var info = stat()
        guard lstat(url.path, &info) == 0 else {
            if errno == ENOENT { return nil }
            throw posixError("Cannot inspect \(url.lastPathComponent)")
        }
        return info.st_mode & S_IFMT
    }

    /// Refuse `.moot` unless it is a directory (after following links) that
    /// `ObsidianAdapter.ensureContainedInVault` places inside the vault.
    private static func ensureContainedDirectory(_ moot: URL, under vaultURL: URL) throws {
        var info = stat()
        guard stat(moot.path, &info) == 0, info.st_mode & S_IFMT == S_IFDIR else {
            throw VaultKitError.adapterError(".moot is not a directory inside the vault")
        }
        try ObsidianAdapter.ensureContainedInVault(moot, under: vaultURL)
    }

    /// The manifest's bytes, or `nil` when absent; a symbolic link or a
    /// non-regular file at the path throws.
    private static func existingBytes(at url: URL) throws -> Data? {
        switch try lstatMode(url) {
        case nil: return nil
        case S_IFLNK?: throw VaultKitError.adapterError("The export manifest path is a symbolic link")
        case S_IFREG?: break
        default: throw VaultKitError.adapterError("The export manifest path is not a regular file")
        }
        let fd = open(url.path, O_RDONLY | O_NOFOLLOW | O_CLOEXEC)
        guard fd >= 0 else { throw posixError("Cannot open the export manifest") }
        let handle = FileHandle(fileDescriptor: fd, closeOnDealloc: true)
        do {
            return try handle.readToEnd() ?? Data()
        } catch {
            throw VaultKitError.adapterError("Cannot read the export manifest")
        }
    }

    /// Write `data` to a new temporary file in `directory`, fsync it, and rename
    /// it over `url`; the temporary file is removed when any step fails.
    private static func replace(_ url: URL, with data: Data, in directory: URL) throws {
        let temp = directory.appendingPathComponent("export-manifest.json.\(UUID().uuidString).tmp")
        let fd = open(temp.path, O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW | O_CLOEXEC, 0o644)
        guard fd >= 0 else { throw posixError("Cannot create the export manifest's temporary file") }
        let handle = FileHandle(fileDescriptor: fd, closeOnDealloc: true)
        do {
            try handle.write(contentsOf: data)
            try handle.synchronize()
            try handle.close()
            guard rename(temp.path, url.path) == 0 else { throw posixError("Cannot replace the export manifest") }
        } catch {
            unlink(temp.path)
            throw error as? VaultKitError ?? .adapterError("Cannot write the export manifest")
        }
    }

    private static func posixError(_ message: String) -> VaultKitError {
        .adapterError("\(message): \(String(cString: strerror(errno)))")
    }
}
