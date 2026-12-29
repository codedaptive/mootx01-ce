// UnixListenOps.swift
//
// The syscall operations `POSIXSocket.listenUnix(path:ops:onStep:)` runs, and
// their real-syscall set.

import Foundation

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// Per-call syscall operations; failures carry errno before cleanup can change it.
struct UnixListenOps {
    var unlink: (String) -> Void
    var socket: () -> (fd: Int32, error: Int32)
    var bind: (Int32) -> Int32
    var chmod: (String, mode_t) -> Int32
    var listen: (Int32, Int32) -> Int32
    var close: (Int32) -> Void

    // Bind takes only the fd, so capture the path to build its sockaddr_un.
    static func system(path: String) -> UnixListenOps {
        UnixListenOps(
            unlink: { path in
                #if canImport(Glibc)
                _ = Glibc.unlink(path)
                #else
                _ = Darwin.unlink(path)
                #endif
            },
            socket: {
                #if canImport(Glibc)
                let fd = Glibc.socket(AF_UNIX, SOCK_STREAM, 0)
                #else
                let fd = Darwin.socket(AF_UNIX, SOCK_STREAM, 0)
                #endif
                return (fd, fd >= 0 ? 0 : errno)
            },
            bind: { fd in
                var addr = sockaddr_un()
                addr.sun_family = sa_family_t(AF_UNIX)
                let cap = MemoryLayout.size(ofValue: addr.sun_path)
                let fits = path.withCString { src in
                    withUnsafeMutablePointer(to: &addr.sun_path) { dst in
                        dst.withMemoryRebound(to: CChar.self, capacity: cap) { dstPtr in
                            guard strlen(src) < cap else { return false }
                            strncpy(dstPtr, src, cap - 1)
                            return true
                        }
                    }
                }
                guard fits else { return ENAMETOOLONG }
                return withUnsafePointer(to: &addr) { p in
                    p.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                        #if canImport(Glibc)
                        let result = Glibc.bind(fd, sa, socklen_t(MemoryLayout<sockaddr_un>.size))
                        #else
                        let result = Darwin.bind(fd, sa, socklen_t(MemoryLayout<sockaddr_un>.size))
                        #endif
                        return result == 0 ? 0 : errno
                    }
                }
            },
            chmod: { path, mode in
                #if canImport(Glibc)
                let result = Glibc.chmod(path, mode)
                #else
                let result = Darwin.chmod(path, mode)
                #endif
                return result == 0 ? 0 : errno
            },
            listen: { fd, backlog in
                #if canImport(Glibc)
                let result = Glibc.listen(fd, backlog)
                #else
                let result = Darwin.listen(fd, backlog)
                #endif
                return result == 0 ? 0 : errno
            },
            close: { fd in
                #if canImport(Glibc)
                _ = Glibc.close(fd)
                #else
                _ = Darwin.close(fd)
                #endif
            }
        )
    }
}
