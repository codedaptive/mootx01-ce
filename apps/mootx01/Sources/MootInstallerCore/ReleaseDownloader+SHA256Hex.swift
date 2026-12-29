// ReleaseDownloader+SHA256Hex.swift
//
// The streamed SHA-256 of a file, shared by the release upgrade and model install.

import CryptoKit
import Foundation
#if canImport(Darwin)
import Darwin
#else
import Glibc
#endif

extension ReleaseDownloader {

    /// The SHA-256 of the file at `fileURL` as lowercase hex, read as a stream
    /// in 1 MiB chunks, so a model tarball of a gigabyte is never loaded whole.
    /// Shared by the release upgrade and `mootx01 models install`.
    ///
    /// - Throws: the read error when the file cannot be opened or read.
    public static func sha256Hex(fileURL: URL) throws -> String {
        let handle = try FileHandle(forReadingFrom: fileURL)
        defer { try? handle.close() }
        var hasher = SHA256()
        // Each chunk inside its own autorelease pool: FileHandle hands the bytes back as an autoreleased object,
        // and without a pool to drain them every chunk would stay resident until the hash returned.
        while try autoreleasepool(invoking: { () throws -> Bool in
            guard let chunk = try handle.read(upToCount: 1 << 20), !chunk.isEmpty else { return false }
            hasher.update(data: chunk)
            return true
        }) {}
        return hasher.finalize().map { String(format: "%02x", $0) }.joined()
    }
}
