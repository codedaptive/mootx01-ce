import Foundation

extension ExchangeAdapter {
    /// Write every byte of `data` to `fd`, fsync it and close it. `fd` is
    /// closed whatever happens; the first failure is the one thrown.
    static func writeSyncAndClose(_ data: Data, to fd: Int32) throws {
        let failure: Int32? = data.withUnsafeBytes { buffer in
            var offset = 0
            while offset < buffer.count, let base = buffer.baseAddress {
                let count = write(fd, base + offset, buffer.count - offset)
                if count >= 0 {
                    offset += count
                } else if errno != EINTR {
                    return errno
                }
            }
            return fsync(fd) == 0 ? nil : errno
        }
        let closeFailure: Int32? = close(fd) == 0 ? nil : errno
        if let code = failure ?? closeFailure { throw systemError(code) }
    }
}
