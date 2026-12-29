// ModelPackageInstaller+FileTree.swift
//
// File-tree helpers of the installer: mode normalizing, removal, capped local copy, tar extraction.

import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif
import ModelRuntimeKit
import MootInstallerCore
import MootProductIdentity

extension ModelPackageInstaller {
    /// Give every directory under `root` mode 0755 and every file 0644, so
    /// the tree can be read, verified and removed whatever modes its archive
    /// carried. Symlinks are not followed (the member checks refuse them).
    static func normalizeModes(_ root: URL) throws {
        let fm = FileManager.default
        func walk(_ url: URL) throws {
            let type = try fm.attributesOfItem(atPath: url.path)[.type] as? FileAttributeType
            if type == .typeDirectory {
                try fm.setAttributes([.posixPermissions: 0o755], ofItemAtPath: url.path)
                for name in try fm.contentsOfDirectory(atPath: url.path) { try walk(url.appendingPathComponent(name)) }
            } else if type == .typeRegular {
                try fm.setAttributes([.posixPermissions: 0o644], ofItemAtPath: url.path)
            }
        }
        try walk(root)
    }

    /// Remove a temporary file or tree if it exists, after `normalizeModes`
    /// so a read-only directory in it cannot block the removal. A path that
    /// does not exist is not an error; any other failure to read it is.
    static func removeTree(_ url: URL) throws {
        var status = stat()
        guard lstat(url.path, &status) == 0 else {
            let code = errno
            if code == ENOENT { return }
            throw ModelInstallError(String(cString: strerror(code)))
        }
        if status.st_mode & S_IFMT == S_IFDIR { try normalizeModes(url) }
        try FileManager.default.removeItem(at: url)
    }

    /// Copy a local tarball through one open that does not follow a link
    /// (`O_NOFOLLOW`; `O_NONBLOCK` so a FIFO cannot hold the open), checking
    /// that descriptor's type and size and counting the bytes copied against
    /// `cap`, so a file swapped or grown after the check is never copied past
    /// it.
    static func copyFileCapped(_ source: URL, to destination: URL, cap: Int64) throws {
        let unreadable = ModelInstallError("the tarball \(source.path) could not be read")
        let notRegular = ModelInstallError("the tarball \(source.path) is not a regular file")
        let descriptor = open(source.path, O_RDONLY | O_NOFOLLOW | O_NONBLOCK | O_CLOEXEC)
        // A link refused by `O_NOFOLLOW` is ELOOP: it is not a regular file.
        guard descriptor >= 0 else { throw errno == ELOOP ? notRegular : unreadable }
        let input = FileHandle(fileDescriptor: descriptor, closeOnDealloc: true)
        var status = stat()
        guard fstat(descriptor, &status) == 0 else { throw unreadable }
        guard status.st_mode & S_IFMT == S_IFREG else { throw notRegular }
        guard Int64(status.st_size) <= cap else {
            throw ModelInstallError("the tarball is \(status.st_size) bytes, more than its pinned files allow (\(cap))")
        }
        guard FileManager.default.createFile(atPath: destination.path, contents: nil),
              let output = FileHandle(forWritingAtPath: destination.path) else {
            throw ModelInstallError("the download could not be written")
        }
        do {
            defer { try? output.close() }
            var total: Int64 = 0
            while true {
                // Each chunk inside its own autorelease pool: FileHandle hands the bytes back as an autoreleased object,
                // and with no pool to drain them every chunk stayed resident until the copy returned.
                let done = try autoreleasepool { () throws -> Bool in
                    let chunk: Data
                    do { chunk = try input.read(upToCount: 1 << 20) ?? Data() }
                    catch { throw ModelInstallError("the transfer failed: \(error.localizedDescription)") }
                    if chunk.isEmpty { return true }
                    total += Int64(chunk.count)
                    guard total <= cap else { throw ModelInstallError("the transfer passed its cap of \(cap) bytes") }
                    do { try output.write(contentsOf: chunk) }
                    catch { throw ModelInstallError("the download could not be written: \(error.localizedDescription)") }
                    return false
                }
                if done { break }
            }
        } catch {
            try? FileManager.default.removeItem(at: destination)
            throw error
        }
    }

    /// Extract `tarball` into `directory` with the system tar (also the
    /// required-model step's extraction, `RequiredModels`).
    static func extract(_ tarball: URL, into directory: URL) throws {
        let tar = Process()
        tar.executableURL = URL(fileURLWithPath: "/usr/bin/tar")
        tar.arguments = ["-xzf", tarball.path, "-C", directory.path]
        tar.standardOutput = FileHandle.nullDevice
        tar.standardError = FileHandle.nullDevice
        try tar.run()
        tar.waitUntilExitByPolling()
        guard tar.terminationStatus == 0 else { throw ModelInstallError("tar exited with status \(tar.terminationStatus)") }
    }
}
