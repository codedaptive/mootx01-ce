// ControlChannelRawUDSClient.swift
//
// The raw POSIX client the control channel suites drive the UDS with.

import Testing
import Foundation
import ObserverSink
@testable import MootManager
@testable import MootManagerTestSupport

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// What one raw client read ended with: every byte received, then the final
/// `read()` return. 0 is EOF (the server closed the connection). -1 is an error,
/// and EAGAIN in `lastErrno` is this client's SO_RCVTIMEO firing.
struct RawUDSRead: Sendable {
    let bytes: [UInt8]
    let lastReturn: Int
    let lastErrno: Int32

    var text: String { String(decoding: bytes, as: UTF8.self) }
}

/// Open a raw client socket to `socketPath`. `receiveTimeoutSeconds` is the
/// SO_RCVTIMEO applied to every read on the returned fd; 0 sets none, so reads
/// wait for data or the peer's close. Returns -1 when the socket or the connect fails.
func rawUDSConnect(socketPath: String, receiveTimeoutSeconds: Int) -> Int32 {
    let fd = socket(AF_UNIX, SOCK_STREAM, 0)
    guard fd >= 0 else { return -1 }

    var addr = sockaddr_un()
    addr.sun_family = sa_family_t(AF_UNIX)
    let pathCapacity = MemoryLayout.size(ofValue: addr.sun_path)
    _ = socketPath.withCString { src in
        withUnsafeMutablePointer(to: &addr.sun_path) { dst in
            dst.withMemoryRebound(to: CChar.self, capacity: pathCapacity) { dstPtr in
                strncpy(dstPtr, src, pathCapacity - 1)
            }
        }
    }
    let connected = withUnsafePointer(to: &addr) { ptr in
        ptr.withMemoryRebound(to: sockaddr.self, capacity: 1) { saPtr in
            connect(fd, saPtr, socklen_t(MemoryLayout<sockaddr_un>.size))
        }
    }
    guard connected == 0 else {
        close(fd)
        return -1
    }

    var timeout = timeval(tv_sec: receiveTimeoutSeconds, tv_usec: 0)
    _ = setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &timeout, socklen_t(MemoryLayout<timeval>.size))
    #if canImport(Darwin)
    // A write into a socket the server has already closed raises SIGPIPE, which
    // would terminate the whole test process. With SO_NOSIGPIPE rawUDSWrite fails
    // with EPIPE instead, and the read that follows reports the closed peer.
    var noSigPipe: Int32 = 1
    _ = setsockopt(fd, SOL_SOCKET, SO_NOSIGPIPE, &noSigPipe, socklen_t(MemoryLayout<Int32>.size))
    #endif
    return fd
}

/// Write `bytes` to `fd`. A write that fails is not reported here: a closed
/// peer shows up as the result of the read that follows. A write to a closed
/// peer must not raise SIGPIPE: Darwin sets SO_NOSIGPIPE in `rawUDSConnect`,
/// and Linux, which has no such option, sends with MSG_NOSIGNAL here.
func rawUDSWrite(_ fd: Int32, _ bytes: [UInt8]) {
    _ = bytes.withUnsafeBytes { buffer in
        #if canImport(Glibc)
        send(fd, buffer.baseAddress, buffer.count, Int32(MSG_NOSIGNAL))
        #else
        write(fd, buffer.baseAddress, buffer.count)
        #endif
    }
}

/// Write `line` to `fd` as UTF-8. Same failure contract as the byte overload.
func rawUDSWrite(_ fd: Int32, _ line: String) {
    rawUDSWrite(fd, Array(line.utf8))
}

/// Read `fd` until the server closes it or the receive timeout fires. The
/// blocking read(2) loop runs on a GCD queue, not the Swift cooperative pool, so
/// a read waiting on a stalled server cannot take a pool thread that the host
/// needs to serve the other client.
func rawUDSReadToEOF(_ fd: Int32) async -> RawUDSRead {
    await withCheckedContinuation { (continuation: CheckedContinuation<RawUDSRead, Never>) in
        DispatchQueue.global(qos: .userInitiated).async {
            var bytes: [UInt8] = []
            var chunk = [UInt8](repeating: 0, count: 4096)
            while true {
                let n = read(fd, &chunk, chunk.count)
                if n > 0 {
                    bytes.append(contentsOf: chunk[0..<n])
                    continue
                }
                if n < 0 && errno == EINTR { continue }
                let err: Int32 = n < 0 ? errno : 0
                continuation.resume(returning: RawUDSRead(bytes: bytes, lastReturn: n, lastErrno: err))
                return
            }
        }
    }
}
