import CryptoKit
import FactExtractionKit
import Foundation
import ModelRuntimeKit

extension FactJudgePackage {
    /// Each of `paths` (package-relative, pinned in `filesSHA256`) is a
    /// regular file, not a symlink, whose SHA-256 is its pin: the check before a
    /// judge's initialiser reads them. `verifyFiles` checks the whole package.
    static func verifyPinnedFiles(directory: URL, paths: [String], filesSHA256: [String: String]) throws {
        for path in paths {
            let url = directory.appendingPathComponent(path)
            // attributesOfItem does not follow a symlink, so a swapped-in link reads as one.
            guard let pin = filesSHA256[path],
                  (try? FileManager.default.attributesOfItem(atPath: url.path)[.type] as? FileAttributeType) == .typeRegular,
                  try sha256(fileAt: url) == pin else {
                throw FactExtractionError.invalidRequest("judge package file hash differs")
            }
        }
    }

    static func verifyFiles(directory: URL, filesSHA256: [String: String]) throws {
        let root = directory.path
        guard let walker = FileManager.default.enumerator(atPath: root) else {
            throw FactExtractionError.invalidRequest("judge package is unreadable")
        }
        var found: [String: String] = [:]
        while let relative = walker.nextObject() as? String {
            let path = (root as NSString).appendingPathComponent(relative)
            let attributes = try? FileManager.default.attributesOfItem(atPath: path)
            let type = attributes?[.type] as? FileAttributeType
            if relative == ModelReceiptFile.fileName {
                if type == .typeDirectory { walker.skipDescendants() }
                let size = (attributes?[.size] as? NSNumber)?.uint64Value
                found[relative] = receiptHash(at: path, type: type, size: size, pin: filesSHA256[relative])
                continue
            }
            switch type {
            case .typeDirectory?: continue
            case .typeRegular?:
                if relative == manifestName || relative == InstalledModelPackage.fileName { continue }
                found[relative] = try sha256(fileAt: URL(fileURLWithPath: path))
            default:
                throw FactExtractionError.invalidRequest("judge package holds a non-regular entry")
            }
        }
        var expected = filesSHA256
        if found[ModelReceiptFile.fileName] == nil { expected[ModelReceiptFile.fileName] = nil }
        guard Set(found.keys) == Set(expected.keys) else { throw FactExtractionError.invalidRequest("judge package file set differs") }
        guard found == expected else { throw FactExtractionError.invalidRequest("judge package file hash differs") }
    }

    private static func receiptHash(at path: String, type: FileAttributeType?, size: UInt64?, pin: String?) -> String? {
        guard type == .typeRegular, pin != nil, let size, size <= UInt64(ModelReceiptFile.maximumBytes) else { return nil }
        return try? sha256(fileAt: URL(fileURLWithPath: path))
    }

    /// A file's SHA-256, read as a stream in 4 MiB chunks: a judge package
    /// holds model files of a gigabyte, which are never loaded whole just to
    /// be hashed.
    private static func sha256(fileAt url: URL) throws -> String {
        guard let handle = try? FileHandle(forReadingFrom: url) else {
            throw FactExtractionError.invalidRequest("judge package file is unreadable")
        }
        defer { try? handle.close() }
        var hasher = SHA256()
        while true {
            // Each chunk is read and hashed inside its own autorelease pool: FileHandle hands the bytes back as an
            // autoreleased object, and with no pool to drain them on an async path every chunk of every file stayed
            // resident until the call returned, so hashing a package cost its whole size in memory.
            let done = try autoreleasepool { () throws -> Bool in
                let chunk: Data?
                do { chunk = try handle.read(upToCount: 4 << 20) }
                catch { throw FactExtractionError.invalidRequest("judge package file is unreadable") }
                guard let chunk, !chunk.isEmpty else { return true }
                hasher.update(data: chunk)
                return false
            }
            if done { break }
        }
        return hasher.finalize().map { String(format: "%02x", $0) }.joined()
    }
}
