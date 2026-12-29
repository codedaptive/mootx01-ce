// POSIXSocket+ListenUnix.swift
//
// The Unix-domain listener at mode 0600, and its observable and injectable overloads.

import Foundation

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension POSIXSocket {

    /// Bind a Unix-domain listening socket at `path` and chmod it to 0600.
    ///
    /// SECURITY: the socket file is created then immediately chmod'd to 0600
    /// (owner read/write only). The filesystem permission bits ARE the access
    /// gate for the privileged control channel (see LOOPBACKHTTP_SPEC §4) — a browser
    /// cannot speak a UDS, so privileged ops stay off the loopback HTTP surface
    /// by construction. Any stale file at `path` is removed first so a leftover
    /// socket from a crashed run cannot block the bind.
    ///
    /// - Parameter path: Filesystem path for the socket.
    /// - Returns: The listening descriptor.
    /// - Throws: `SocketError` on any syscall failure.
    public static func listenUnix(path: String) throws -> Int32 {
        try listenUnix(path: path) { _ in }
    }

    /// Create a Unix-domain listener with synchronous observation between its steps.
    ///
    /// For a caller that must observe or act between the steps, for example to change
    /// the socket file's mode after `.bound`. No caller in this repository uses it;
    /// ListenUnixOrderTests records the steps through the internal
    /// `listenUnix(path:ops:onStep:)`. The callback is
    /// non-throwing, is not stored, and receives only the step, never the descriptor.
    /// The library always chmods to 0600 after `.bound` returns and before listen;
    /// the caller can neither skip that chmod nor choose its mode. A callback that
    /// changes the file's mode is the caller's own act; the library does not re-check it.
    ///
    /// - Parameters:
    ///   - path: Filesystem path for the socket; any stale file is removed first.
    ///   - onStep: Called after bind, after chmod to 0600, and after listen succeed.
    /// - Returns: The listening descriptor, which the caller owns.
    /// - Throws: `SocketError` on syscall failure or an oversized path.
    public static func listenUnix(path: String, onStep: (UnixListenStep) -> Void) throws -> Int32 {
        try listenUnix(path: path, ops: .system(path: path), onStep: onStep)
    }

    /// Injects syscall operations so tests can verify ordering and failure cleanup without a socket.
    static func listenUnix(path: String, ops: UnixListenOps, onStep: (UnixListenStep) -> Void) throws -> Int32 {
        ops.unlink(path) // remove a stale socket if present (ignore failure)

        let socket = ops.socket()
        guard socket.fd >= 0 else { throw SocketError.syscall("socket", socket.error) }
        let fd = socket.fd

        // Match the C-string path used by bind, reserving space for its NUL.
        let cap = MemoryLayout.size(ofValue: sockaddr_un().sun_path)
        guard path.withCString({ strlen($0) < cap }) else {
            ops.close(fd)
            throw SocketError.pathTooLong
        }

        let bindError = ops.bind(fd)
        guard bindError == 0 else {
            ops.close(fd)
            throw SocketError.syscall("bind", bindError)
        }
        onStep(.bound)

        // Apply owner-only mode after the bound callback, before any connection
        // can be accepted through this listener.
        let chmodError = ops.chmod(path, 0o600)
        guard chmodError == 0 else {
            ops.close(fd)
            ops.unlink(path)
            throw SocketError.syscall("chmod", chmodError)
        }
        onStep(.ownerOnly)

        let listenError = ops.listen(fd, 16)
        guard listenError == 0 else {
            ops.close(fd)
            ops.unlink(path)
            throw SocketError.syscall("listen", listenError)
        }
        onStep(.listening)
        return fd
    }
}
