// RequiredModels+Verify.swift
//
// Verifying a package against its pins, the directory digest, and the symlink-refusing tree copy.

import CryptoKit
import Foundation
import MootInstallerCore
import MootProductIdentity

extension RequiredModels {
    /// Why the package at `directory` does not verify, or nil when every pin
    /// holds: each pinned file is a regular file (not a link) of the pinned
    /// sha256, each pinned directory a directory of the pinned digest.
    /// Files the list does not pin are allowed.
    static func verify(_ package: Package, at directory: URL) -> String? {
        var status = stat()
        guard lstat(directory.path, &status) == 0, status.st_mode & S_IFMT == S_IFDIR else {
            return "\(directory.path) is not a directory"
        }
        for pin in package.pins {
            let url = directory.appendingPathComponent(pin.path, isDirectory: pin.isDirectory)
            guard lstat(url.path, &status) == 0 else { return "\(pin.path) is missing" }
            let kind = status.st_mode & S_IFMT
            do {
                if pin.isDirectory {
                    guard kind == S_IFDIR else { return "\(pin.path) is not a directory" }
                    let digest = try directoryDigest(url)
                    guard digest == pin.sha256 else { return "\(pin.path) digest \(digest) differs from the list's \(pin.sha256)" }
                } else {
                    guard kind == S_IFREG else { return "\(pin.path) is not a regular file" }
                    let digest = try ReleaseDownloader.sha256Hex(fileURL: url)
                    guard digest == pin.sha256 else { return "\(pin.path) sha256 \(digest) differs from the list's \(pin.sha256)" }
                }
            } catch {
                return "\(pin.path) could not be read: \((error as? ModelInstallError)?.reason ?? "\(error)")"
            }
        }
        return nil
    }

    /// The mootx01-directory-sha256-v1 digest of `directory`, the twin of
    /// manifest_tools.py `directory_sha256`: the domain tag, then for each
    /// regular file in order of its POSIX relative path's UTF-8 bytes (the
    /// same order as Python's code-point sort), u64 big-endian path length,
    /// the path, u64 big-endian size, the bytes. A symlink anywhere is
    /// refused, so the digest never depends on a target outside the
    /// directory; a directory with no file is refused.
    static func directoryDigest(_ directory: URL) throws -> String {
        var files: [(path: String, url: URL)] = []
        func walk(_ url: URL, relative: String) throws {
            var status = stat()
            guard lstat(url.path, &status) == 0 else { throw ModelInstallError("\(url.path) could not be read") }
            switch status.st_mode & S_IFMT {
            case S_IFLNK: throw ModelInstallError("a symlink is not allowed in a directory package: \(relative)")
            case S_IFDIR:
                for name in try FileManager.default.contentsOfDirectory(atPath: url.path) {
                    try walk(url.appendingPathComponent(name), relative: relative.isEmpty ? name : "\(relative)/\(name)")
                }
            case S_IFREG: files.append((relative, url))
            default: break
            }
        }
        try walk(directory, relative: "")
        guard !files.isEmpty else { throw ModelInstallError("the directory package holds no file: \(directory.path)") }
        files.sort { $0.path.utf8.lexicographicallyPrecedes($1.path.utf8) }
        var hasher = SHA256()
        hasher.update(data: directoryDigestDomain)
        func bigEndian(_ value: UInt64) -> Data { withUnsafeBytes(of: value.bigEndian) { Data($0) } }
        for file in files {
            let pathBytes = Data(file.path.utf8)
            hasher.update(data: bigEndian(UInt64(pathBytes.count)))
            hasher.update(data: pathBytes)
            guard let handle = FileHandle(forReadingAtPath: file.url.path) else {
                throw ModelInstallError("\(file.path) could not be opened")
            }
            defer { try? handle.close() }
            let size = try handle.seekToEnd()
            try handle.seek(toOffset: 0)
            hasher.update(data: bigEndian(size))
            var total: UInt64 = 0
            while true {
                let chunk = try autoreleasepool { try handle.read(upToCount: 1 << 20) ?? Data() }
                if chunk.isEmpty { break }
                total += UInt64(chunk.count)
                hasher.update(data: chunk)
            }
            // A file that changed size while it was read would frame a length
            // its bytes do not match.
            guard total == size else { throw ModelInstallError("\(file.path) changed while it was read") }
        }
        return hasher.finalize().map { String(format: "%02x", $0) }.joined()
    }

    /// Copy the tree at `source` to `destination` (which must not exist):
    /// directories and regular files only; a symlink anywhere is refused, so a
    /// payload can never place a link in the share slot.
    static func copyTree(_ source: URL, to destination: URL) throws {
        var status = stat()
        guard lstat(source.path, &status) == 0 else { throw ModelInstallError("\(source.path) could not be read") }
        switch status.st_mode & S_IFMT {
        case S_IFLNK: throw ModelInstallError("\(source.path) is a symlink")
        case S_IFDIR:
            try FileManager.default.createDirectory(at: destination, withIntermediateDirectories: false)
            for name in try FileManager.default.contentsOfDirectory(atPath: source.path) {
                try copyTree(source.appendingPathComponent(name), to: destination.appendingPathComponent(name))
            }
        case S_IFREG: try FileManager.default.copyItem(at: source, to: destination)
        default: break
        }
    }
}
