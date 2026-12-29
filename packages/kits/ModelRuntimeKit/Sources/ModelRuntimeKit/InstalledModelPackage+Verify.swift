import CryptoKit
import Foundation

extension InstalledModelPackage {
    /// Verify `directory` against the record: it holds exactly the listed
    /// files (plus the record), none a symlink or other non-regular file,
    /// each of its pinned size (checked before reading) and sha256.
    ///
    /// - Throws: `InstalledModelPackageError` naming the first difference.
    public func verify(directory: URL) throws {
        let present = try Self.regularFiles(under: directory)
        let listed = Set(files.map(\.path))
        if let extra = present.subtracting(listed).subtracting([Self.fileName]).sorted().first {
            throw InstalledModelPackageError("model package holds \(extra), which its record does not list")
        }
        for file in files {
            guard present.contains(file.path) else { throw InstalledModelPackageError("model package is missing \(file.path)") }
            try Self.verify(file, at: directory.appendingPathComponent(file.path))
        }
    }

    /// One file against its pin: its size first (an oversized file is never
    /// read), then its sha256, streamed and read no further than the pin.
    ///
    /// - Throws: `InstalledModelPackageError` naming the difference.
    public static func verify(_ file: File, at url: URL) throws {
        guard let attributes = try? FileManager.default.attributesOfItem(atPath: url.path),
              attributes[.type] as? FileAttributeType == .typeRegular,
              let size = (attributes[.size] as? NSNumber)?.int64Value else {
            throw InstalledModelPackageError("\(file.path) is not a regular file")
        }
        guard size == file.bytes else {
            throw InstalledModelPackageError("\(file.path) is \(size) bytes; the manifest pins \(file.bytes)")
        }
        guard try sha256Hex(of: url, limit: file.bytes) == file.sha256 else {
            throw InstalledModelPackageError("\(file.path) does not match its pinned sha256")
        }
    }

    /// The streamed sha256 of the file at `url`, refusing a file that holds
    /// more than `limit` bytes while it is read.
    static func sha256Hex(of url: URL, limit: Int64) throws -> String {
        guard let handle = try? FileHandle(forReadingFrom: url) else { throw InstalledModelPackageError("\(url.lastPathComponent) is unreadable") }
        defer { try? handle.close() }
        var hash = SHA256(); var count: Int64 = 0
        while true {
            // Each iteration reads at most 1 MiB and hashes it inside its own autorelease pool. FileHandle returns the
            // bytes as an autoreleased object, and the pool drains that object when the iteration ends, before the next
            // read. The pool bounds one iteration's temporaries; it does not promise that resident memory equals one chunk.
            let done = try autoreleasepool { () throws -> Bool in
                let chunk: Data
                do { chunk = try handle.read(upToCount: 1 << 20) ?? Data() }
                catch { throw InstalledModelPackageError("\(url.lastPathComponent) is unreadable") }
                if chunk.isEmpty { return true }
                count += Int64(chunk.count)
                // The file grew past its pin while it was read.
                guard count <= limit else { throw InstalledModelPackageError("\(url.lastPathComponent) grew past its pinned size") }
                hash.update(data: chunk)
                return false
            }
            if done { break }
        }
        return hash.finalize().map { String(format: "%02x", $0) }.joined()
    }
}
