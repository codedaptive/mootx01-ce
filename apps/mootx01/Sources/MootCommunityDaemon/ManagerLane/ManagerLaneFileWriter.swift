// ManagerLaneFileWriter.swift
//
// Atomic owner-only file writes for the manager lane's verifier and port files.

import Foundation
#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

enum ManagerLaneFileWriter {
    /// Writes `data` to `url` atomically: a uniquely named temp file in the same
    /// directory, created with mode 0600 (so the content is never readable by others,
    /// even before the rename), written, fsynced, then renamed over `url`. The temp
    /// file is removed on any failure. The unique name means a temp left by a crash
    /// never blocks a later write.
    static func writeAtomically(_ data: Data, to url: URL) throws {
        let tempPath = url.deletingLastPathComponent()
            .appendingPathComponent(".\(url.lastPathComponent).\(UUID().uuidString).tmp").path
        let fd = open(tempPath, O_WRONLY | O_CREAT | O_EXCL, 0o600)
        guard fd >= 0 else { throw ManagerLaneFileError(call: "open", code: errno) }
        let failure = fillAndSync(fd, with: data)
        let closeFailed = close(fd) != 0
        if let failure {
            unlink(tempPath)
            throw failure
        }
        if closeFailed {
            let closeError = ManagerLaneFileError(call: "close", code: errno)
            unlink(tempPath)
            throw closeError
        }
        guard rename(tempPath, url.path) == 0 else {
            let renameError = ManagerLaneFileError(call: "rename", code: errno)
            unlink(tempPath)
            throw renameError
        }
    }

    /// Writes every byte of `data` to `fd` and fsyncs it; the failing call, or nil.
    private static func fillAndSync(_ fd: Int32, with data: Data) -> ManagerLaneFileError? {
        let writeFailure = data.withUnsafeBytes { bytes -> ManagerLaneFileError? in
            var offset = 0
            while offset < bytes.count {
                let written = write(fd, bytes.baseAddress?.advanced(by: offset), bytes.count - offset)
                guard written > 0 else { return ManagerLaneFileError(call: "write", code: errno) }
                offset += written
            }
            return nil
        }
        if let writeFailure { return writeFailure }
        return fsync(fd) == 0 ? nil : ManagerLaneFileError(call: "fsync", code: errno)
    }
}
