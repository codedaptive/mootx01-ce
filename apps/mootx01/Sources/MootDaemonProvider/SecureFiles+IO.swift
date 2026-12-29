import Foundation

extension SecureFiles {

    /// `read(2)` that retries on `EINTR`. A signal arriving mid-copy is not a
    /// data fault, and turning it into a refusal would make a multi-gigabyte
    /// migration spuriously fail; every OTHER error still throws (fail-closed).
    static func readRetrying(
        _ fd: Int32, _ buffer: inout [UInt8], _ count: Int
    ) throws -> Int {
        while true {
            let result = read(fd, &buffer, count)
            if result >= 0 { return result }
            if errno == EINTR { continue }
            throw DaemonProviderError.hygieneViolation(.unopenable)
        }
    }

    /// `write(2)` of exactly `count` bytes from `buffer`, retrying `EINTR` and
    /// short writes. Returns only when every byte is written.
    static func writeFully(
        _ fd: Int32, _ buffer: [UInt8], _ count: Int
    ) throws {
        var written = 0
        while written < count {
            let result = buffer.withUnsafeBufferPointer { pointer -> Int in
                write(fd, pointer.baseAddress! + written, count - written)
            }
            if result > 0 {
                written += result
                continue
            }
            if result < 0 && errno == EINTR { continue }
            throw DaemonProviderError.hygieneViolation(.unopenable)
        }
    }

    /// `fsync` the directory containing `url` so a newly created or renamed
    /// entry is durable, CHECKED: requires the file AND its
    /// parent to be synced, so an unopenable or unsyncable parent is a
    /// durability failure and refuses rather than passing silently.
    internal static func fsyncParentDirectory(of url: URL) throws {
        let directory = url.deletingLastPathComponent()
        let directoryFD = open(directory.path, O_RDONLY | O_CLOEXEC | O_DIRECTORY)
        guard directoryFD >= 0 else {
            throw DaemonProviderError.hygieneViolation(.unopenable)
        }
        defer { close(directoryFD) }
        var result = fsync(directoryFD)
        while result != 0 && errno == EINTR { result = fsync(directoryFD) }
        guard result == 0 else {
            throw DaemonProviderError.hygieneViolation(.unopenable)
        }
    }

    /// Read every byte from a validated descriptor. For SMALL state files
    /// only (descriptor, generations, journal, receipt — all size-bounded by
    /// their own strict decoders). Large-file paths use the streaming
    /// primitives in `SecureFiles+Streaming.swift`.
    public static func readAll(fd: Int32) throws -> [UInt8] {
        var bytes = [UInt8]()
        var buffer = [UInt8](repeating: 0, count: 4096)
        while true {
            // EINTR retried here too, so a signal cannot truncate a state
            // record into a "torn" verdict (same posture as the streaming
            // reads; every other error still refuses).
            let count = try readRetrying(fd, &buffer, buffer.count)
            if count == 0 { break }
            bytes.append(contentsOf: buffer[0..<count])
        }
        return bytes
    }
}
