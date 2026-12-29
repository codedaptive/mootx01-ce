// LoopbackHTTPTestClient.swift
//
// A raw-socket HTTP/1.1 client for the moot-mgr loopback test suites. The blocking
// exchange is in blockingLoopbackExchange.swift. `closedLoopbackDaemonBase()`
// (closedLoopbackDaemonBase.swift) is the closed-port daemon base that the suites
// pass to `ResidentHostConfig.daemonBase` when they expect no daemon.
//
// WHY NOT URLSession: on the `macos-26` GitHub Actions runner, every
// `URLSession.shared` request to `http://127.0.0.1:<port>` hangs and fails with
// `NSURLErrorTimedOut` (-1001) while the loopback server is up. A raw socket to
// the same port works, so the client does not depend on URLSession's proxy or
// connectivity configuration.
//
// WHY GCD, NOT Task.detached: the blocking socket syscalls must NOT run on the
// Swift cooperative thread pool. `Task.detached` uses that pool, and under
// parallel test execution (~20 suites at once) blocking it starves the same
// pool the server's async accept/serve work runs on — connect() succeeds but
// the request is never serviced, so the read returns an empty response. Running
// the blocking exchange on a GCD global-queue thread keeps the cooperative pool
// free, so the suites stay green in parallel.
//
// moot-mgr's `HTTPReadAPI` closes the connection after each response
// (`send(fd:)` then `close(fd)`), so writing `Connection: close` and reading to
// EOF yields the complete response; an `SO_RCVTIMEO` safety net keeps a
// misbehaving server from hanging the worker thread.

import Testing
import Foundation

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// Perform one HTTP/1.1 request against a loopback server on `127.0.0.1:<port>`
/// using a raw socket (no URLSession — see file header for why). The blocking
/// socket I/O runs on a GCD thread so it never blocks the cooperative pool.
func loopbackHTTP(
    port: UInt16,
    method: String = "GET",
    path: String,
    headers: [String: String] = [:],
    body: Data? = nil
) async throws -> LoopbackHTTPResponse {
    let bodyData = body ?? Data()

    // Build the request once. `Connection: close` → the server closes the
    // socket after the response, so the read loop ends on EOF and the body is
    // known to be complete.
    var head = "\(method) \(path) HTTP/1.1\r\n"
    head += "Host: 127.0.0.1:\(port)\r\n"
    head += "Connection: close\r\n"
    for (k, v) in headers { head += "\(k): \(v)\r\n" }
    head += "Content-Length: \(bodyData.count)\r\n\r\n"
    // Immutable so the concurrently executing closure below captures a value,
    // not a mutable variable.
    let request = Array(head.utf8) + bodyData

    return try await withCheckedThrowingContinuation { (cont: CheckedContinuation<LoopbackHTTPResponse, Error>) in
        DispatchQueue.global(qos: .userInitiated).async {
            do {
                cont.resume(returning: try blockingLoopbackExchange(port: port, request: request))
            } catch {
                cont.resume(throwing: error)
            }
        }
    }
}
