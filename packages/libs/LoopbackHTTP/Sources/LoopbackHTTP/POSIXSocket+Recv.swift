// POSIXSocket+Recv.swift
//
// Reading up to a byte count from a socket.

import Foundation

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension POSIXSocket {

    /// Read up to `max` bytes. Returns the data read (possibly empty on EOF) or
    /// nil on error.
    public static func recv(_ fd: Int32, max: Int) -> Data? {
        var buf = [UInt8](repeating: 0, count: max)
        let n = buf.withUnsafeMutableBytes { read(fd, $0.baseAddress, max) }
        if n < 0 { return nil }
        return Data(buf[0..<n])
    }
}
