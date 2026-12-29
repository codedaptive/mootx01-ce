// UDSControlTestClient.swift
//
// A shared raw-socket client for the moot-mgr control-channel test suites.
//
// WHY GCD, NOT Task.detached: blocking socket syscalls on Swift's cooperative
// pool starve the host's async accept/serve work under parallel test execution.
// A continuation suspends the caller while a GCD global-queue worker performs
// the entire blocking exchange, leaving the host's cooperative pool available.
//
// The server sends JSON plus a newline, then closes. udsRoundTrip reads through
// that first newline or EOF, with a 64 KiB cap and a total deadline. Its reads
// wait in poll() on the remaining deadline rather than re-arming SO_RCVTIMEO:
// Darwin refuses setsockopt(SO_RCVTIMEO) with EINVAL on a socket closed in both
// directions (server closed, client half-closed), even with the reply buffered.
// udsRoundTripToClose waits for the server's close without a client deadline.
// Failures return an empty string, which callers reject with content assertions.

import Foundation
import Dispatch

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// Exchange one request line over UDS without blocking Swift's cooperative pool.
/// The 30-second default leaves headroom over the server's two-second deadline
/// and the 7.6-second server / 12.6-second client delays measured under suite load.
/// Set `halfCloseWrite` to terminate a newline-free request with EOF after its complete write.
/// Every read follows a poll() readiness report bounded by the remaining total
/// deadline; no socket option is set after the request is sent.
func udsRoundTrip(socketPath: String, request: String, timeoutSeconds: Int = 30,
                  halfCloseWrite: Bool = false) async -> String {
    await withCheckedContinuation { (continuation: CheckedContinuation<String, Never>) in
        DispatchQueue.global(qos: .userInitiated).async {
            let response: String = {
                // Checked arithmetic keeps even an extreme caller-supplied timeout
                // from trapping or wrapping the monotonic deadline.
                guard timeoutSeconds > 0, let seconds = UInt64(exactly: timeoutSeconds) else { return "" }
                let (nanoseconds, overflow) = seconds.multipliedReportingOverflow(by: 1_000_000_000)
                guard !overflow else { return "" }
                let (deadline, deadlineOverflow) = DispatchTime.now().uptimeNanoseconds.addingReportingOverflow(nanoseconds)
                guard !deadlineOverflow else { return "" }

                let fd = socket(AF_UNIX, SOCK_STREAM, 0)
                guard fd >= 0 else { return "" }
                defer { close(fd) }

                func setRemainingTimeout(_ option: Int32) -> Bool {
                    let now = DispatchTime.now().uptimeNanoseconds
                    guard now < deadline else { return false }
                    // An all-zero timeval disables the timeout; retain at least
                    // one microsecond, even at the very end of the total window.
                    let microseconds = max(1, (deadline - now) / 1_000)
                    guard let wholeSeconds = time_t(exactly: microseconds / 1_000_000),
                          let fraction = suseconds_t(exactly: microseconds % 1_000_000) else { return false }
                    var timeout = timeval(tv_sec: wholeSeconds, tv_usec: fraction)
                    return setsockopt(fd, SOL_SOCKET, option, &timeout, socklen_t(MemoryLayout<timeval>.size)) == 0
                }
                guard setRemainingTimeout(SO_SNDTIMEO), setRemainingTimeout(SO_RCVTIMEO) else { return "" }
                #if !canImport(Glibc)
                // A peer closing during a write is an empty-response failure,
                // not a SIGPIPE that terminates the test process.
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
                    guard setRemainingTimeout(SO_SNDTIMEO) else { return "" }
                    let count = bytes.withUnsafeBytes { buffer in
                        #if canImport(Glibc)
                        send(fd, buffer.baseAddress!.advanced(by: written), buffer.count - written, Int32(MSG_NOSIGNAL))
                        #else
                        write(fd, buffer.baseAddress!.advanced(by: written), buffer.count - written)
                        #endif
                    }
                    if count < 0 && errno == EINTR { continue }
                    guard count > 0 else { return "" }
                    written += count
                }

                // Signal EOF only after every request byte has been sent, while
                // keeping the read side open for the server's response.
                if halfCloseWrite {
                    guard shutdown(fd, SHUT_WR) == 0 else { return "" }
                }

                let cap = 64 * 1024
                var received = [UInt8]()
                var chunk = [UInt8](repeating: 0, count: 4096)
                func waitReadable() -> Bool {
                    while true {
                        let now = DispatchTime.now().uptimeNanoseconds
                        guard now < deadline else { return false }
                        // Round up to whole milliseconds so a sub-millisecond remainder
                        // still waits at least 1 ms rather than polling with zero.
                        let remainingMilliseconds = Int32(clamping: (deadline - now - 1) / 1_000_000 + 1)
                        var readiness = pollfd(fd: fd, events: Int16(POLLIN), revents: 0)
                        let ready = poll(&readiness, 1, remainingMilliseconds)
                        if ready > 0 { return true }
                        guard ready < 0, errno == EINTR else { return false }
                    }
                }
                while received.count < cap {
                    guard waitReadable() else { return "" }
                    let count = read(fd, &chunk, min(chunk.count, cap - received.count))
                    if count < 0 && errno == EINTR { continue }
                    guard count >= 0 else { return "" }
                    if count == 0 { return String(bytes: received, encoding: .utf8) ?? "" }
                    let end = chunk[..<count].firstIndex(of: 0x0A).map { $0 + 1 } ?? count
                    received.append(contentsOf: chunk[..<end])
                    if chunk[end - 1] == 0x0A {
                        return String(bytes: received, encoding: .utf8) ?? ""
                    }
                }
                // Do not present a truncated over-cap response as a valid reply.
                return ""
            }()
            continuation.resume(returning: response)
        }
    }
}
