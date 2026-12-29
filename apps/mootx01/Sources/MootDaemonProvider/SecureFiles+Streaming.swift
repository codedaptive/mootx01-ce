import Foundation
import CryptoKit

extension SecureFiles {

    public static func streamingDigestHex(fd: Int32) throws -> String {
        var hasher = SHA256()
        var buffer = [UInt8](repeating: 0, count: streamChunkBytes)
        while true {
            let count = try readRetrying(fd, &buffer, buffer.count)
            if count == 0 { break }
            buffer.withUnsafeBytes { raw in
                hasher.update(bufferPointer: UnsafeRawBufferPointer(rebasing: raw[0..<count]))
            }
        }
        return hasher.finalize().map { String(format: "%02x", $0) }.joined()
    }

    /// SHA-256 hex of the file at `url`, opened through the FULL hygiene
    /// matrix and streamed (bounded memory).
    public static func streamingDigestHex(of url: URL) throws -> String {
        let fd = try openValidated(url, flags: O_RDONLY, create: false)
        defer { close(fd) }
        return try streamingDigestHex(fd: fd)
    }

    /// Copy `source` to `destination` in fixed-size chunks, hashing each chunk
    /// AS IT IS READ and writing that same chunk before the next read, then
    /// `fsync` the file and its parent directory.
    ///
    /// Precisely what the digest covers: the bytes read from `source`, each of
    /// which is then written to completion (a short write is retried until the
    /// chunk is fully written, and any write fault throws). So the digest
    /// describes the source bytes, and the copy is proven complete rather than
    /// the digest being computed from the destination — one pass, no second
    /// read to race, and no window in which a hashed byte went unwritten.
    ///
    /// Streaming and single-pass on purpose: a copy that first slurps and then
    /// re-reads to digest holds the whole estate twice and can be raced
    /// between the two passes.
    ///
    /// The destination is created with `O_EXCL` — a pre-existing file at the
    /// transaction's incoming path is an attack or a bug, and either refuses.
    ///
    /// - Returns: Lowercase hex digest of the copied bytes.
    public static func streamingCopyDigestHex(from source: URL, to destination: URL) throws -> String {
        let sourceFD = try openValidated(source, flags: O_RDONLY, create: false)
        defer { close(sourceFD) }
        let destinationFD = try openValidated(
            destination, flags: O_WRONLY | O_EXCL, create: true
        )
        var closed = false
        defer { if !closed { close(destinationFD) } }

        var hasher = SHA256()
        var buffer = [UInt8](repeating: 0, count: streamChunkBytes)
        while true {
            let readCount = try readRetrying(sourceFD, &buffer, buffer.count)
            if readCount == 0 { break }
            buffer.withUnsafeBytes { raw in
                hasher.update(bufferPointer: UnsafeRawBufferPointer(rebasing: raw[0..<readCount]))
            }
            try writeFully(destinationFD, buffer, readCount)
        }
        var syncResult = fsync(destinationFD)
        while syncResult != 0 && errno == EINTR { syncResult = fsync(destinationFD) }
        guard syncResult == 0 else {
            throw DaemonProviderError.hygieneViolation(.unopenable)
        }
        close(destinationFD)
        closed = true
        // The parent fsync is CHECKED — a durable
        // file behind a non-durable directory entry is not a durable copy.
        try fsyncParentDirectory(of: destination)
        return hasher.finalize().map { String(format: "%02x", $0) }.joined()
    }

}
