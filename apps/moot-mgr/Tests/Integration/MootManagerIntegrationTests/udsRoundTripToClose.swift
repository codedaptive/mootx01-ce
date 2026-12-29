// udsRoundTripToClose.swift
//
// The close-delimited exchange of the shared control-channel UDS client
// (UDSControlTestClient.swift): it waits for the server's close without a client deadline.

import Foundation
import Dispatch

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// Exchange a request and wait for the server's close, an event rather than a
/// client deadline (R-329 item 2). `ControlChannel.controlReadDeadline` bounds the
/// server's request read, and the server closes every connection it serves, so
/// the reply ends at that close. There are no send or receive socket timeouts.
/// A server that accepts and never closes can hang this call. A caller may declare
/// a `.timeLimit`, and the test job may have its own limit; neither is a socket timeout.
/// The blocking I/O stays on a worker outside the cooperative pool.
func udsRoundTripToClose(socketPath: String, request: String) async -> String {
    await withCheckedContinuation { (continuation: CheckedContinuation<String, Never>) in
        DispatchQueue.global(qos: .userInitiated).async {
            let response: String = {
                let fd = socket(AF_UNIX, SOCK_STREAM, 0)
                guard fd >= 0 else { return "" }
                defer { close(fd) }

                #if !canImport(Glibc)
                // A server close during the write must not terminate the test process.
                var noSignal: Int32 = 1
                guard setsockopt(fd, SOL_SOCKET, SO_NOSIGPIPE, &noSignal, socklen_t(MemoryLayout<Int32>.size)) == 0 else { return "" }
                #endif

                var addr = sockaddr_un()
                addr.sun_family = sa_family_t(AF_UNIX)
                let capacity = MemoryLayout.size(ofValue: addr.sun_path)
                guard !socketPath.utf8.contains(0), socketPath.utf8.count < capacity else { return "" }
                _ = socketPath.withCString { source in
                    withUnsafeMutablePointer(to: &addr.sun_path) { destination in
                        destination.withMemoryRebound(to: CChar.self, capacity: capacity) {
                            strncpy($0, source, capacity - 1)
                        }
                    }
                }
                let connected = withUnsafePointer(to: &addr) { pointer in
                    pointer.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                        connect(fd, $0, socklen_t(MemoryLayout<sockaddr_un>.size))
                    }
                }
                guard connected == 0 else { return "" }

                let bytes = Array(request.utf8)
                var written = 0
                while written < bytes.count {
                    let count = bytes.withUnsafeBytes { buffer in
                        guard let baseAddress = buffer.baseAddress else { return -1 }
                        #if canImport(Glibc)
                        return send(fd, baseAddress.advanced(by: written), buffer.count - written, Int32(MSG_NOSIGNAL))
                        #else
                        return write(fd, baseAddress.advanced(by: written), buffer.count - written)
                        #endif
                    }
                    if count < 0 && errno == EINTR { continue }
                    guard count > 0 else { return "" }
                    written += count
                }

                var received = [UInt8]()
                var chunk = [UInt8](repeating: 0, count: 4096)
                while true {
                    let count = read(fd, &chunk, chunk.count)
                    if count < 0 && errno == EINTR { continue }
                    guard count >= 0 else { return "" }
                    if count == 0 { return String(bytes: received, encoding: .utf8) ?? "" }
                    received.append(contentsOf: chunk[..<count])
                }
            }()
            continuation.resume(returning: response)
        }
    }
}
