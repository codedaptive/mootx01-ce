// HTTPReadAPI+Connection.swift
//
// Reading, gating and serving one accepted connection.

import Foundation
import MootProductIdentity
import OSLog
import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// Maximum request body the moot-mgr HTTP listener reads, in bytes (64 KiB).
///
/// Shared with the Rust port's `MAX_BODY_BYTES`: both ports keep this same value,
/// so a body one port accepts the other accepts. A declared Content-Length above
/// this cap, and a body the peer cut short, both come back as 413
/// `payload_too_large`. The header cap is left at LoopbackHTTP's default.
private let MootMgrMaxBodyBytes: Int = 64 * 1024

extension HTTPReadAPI {
    // MARK: - Connection handling

    /// Read the request OFF the Swift cooperative pool.
    ///
    /// `HTTPRequest.read` is a BLOCKING syscall (bounded by the 30s SO_RCVTIMEO
    /// it sets below, and by a peer that trickles bytes). Running it directly in
    /// the per-connection `Task` occupies a cooperative-pool thread for that
    /// whole window; under parallel load (especially the CI runner) that starves
    /// the pool, so other connections' Tasks cannot reach `serve` promptly. Each
    /// such connection keeps its admission slot for the whole delay. Bridging the
    /// blocking read onto a GCD worker SUSPENDS the Task (freeing the cooperative
    /// thread) while the read blocks.
    private static func readRequestOffPool(_ fd: Int32) async -> HTTPRequest? {
        await withCheckedContinuation { (cont: CheckedContinuation<HTTPRequest?, Never>) in
            DispatchQueue.global(qos: .userInitiated).async {
                // Bound blocking reads: a peer that trickles bytes cannot stall the
                // worker longer than this window.
                var tv = timeval(tv_sec: 30, tv_usec: 0)
                setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &tv, socklen_t(MemoryLayout<timeval>.size))
                // Body cap is explicit (MootMgrMaxBodyBytes); the header cap is the default.
                cont.resume(returning: HTTPRequest.read(fd: fd, maxBodyBytes: MootMgrMaxBodyBytes))
            }
        }
    }

    /// Serve one accepted connection: read the request, gate it, route it, respond.
    func serve(_ fd: Int32) async {
        guard let request = await Self.readRequestOffPool(fd) else { close(fd); return }

        // The request gate. It runs for EVERY method, before the SSE upgrade and
        // before routing, and the order is part of the contract: a bad Host is 421
        // even when its Origin and body are also bad, and a bad Origin is 403 even
        // when its body is truncated.
        //
        // LoopbackHTTP keys `headers` by each name as written, ASCII A-Z folded to a-z.
        // A head with a bare CR or LF, an obs-fold line, a field name that is not a
        // token (empty, SP/HTAB before the colon, any non-tchar such as U+00A0 or
        // U+212A), a Content-Length that is not 1*DIGIT within Int after trimming
        // SP/HTAB, or Content-Length repeated with differing values reads as nil and
        // is closed unanswered above.
        //
        // A browser always sends Host, so a DNS-rebinding page (a non-loopback name
        // that resolves to 127.0.0.1) is refused 421. A present, non-loopback Origin
        // is refused 403, which blocks cross-origin browser pages. Absent Host and
        // Origin, or empty after trimming SP and HTAB, are allowed (curl, native). A body
        // shorter than its declared Content-Length is refused 413, so no route acts
        // on a partial body.
        if !Self.isLoopbackHost(request.headers["host"]) {
            HTTPResponse.json(status: 421, body: Data(#"{"error":"misdirected_request"}"#.utf8)).send(fd: fd)
            close(fd)
            return
        }
        guard Self.isOriginAllowed(request.origin) else {
            HTTPResponse.json(status: 403, body: Data(#"{"error":"forbidden_origin"}"#.utf8)).send(fd: fd)
            close(fd)
            return
        }
        guard !request.isBodyTruncated else {
            HTTPResponse.json(status: 413, body: Data(#"{"error":"payload_too_large"}"#.utf8)).send(fd: fd)
            close(fd)
            return
        }

        // The SSE live-tail is the one streaming path. It is decided here, after the
        // gate and before routing: LoopbackHTTP's response writer is buffered-only,
        // and the stream's source + lifetime are the consumer's.
        // streamEvents owns the fd from here and closes it when the stream ends.
        if request.method == "GET", request.path == "/api/events", request.wantsEventStream {
            // SSE concurrent-connection cap. A stream keeps its connGate slot for its
            // whole lifetime (it runs inside this connection's Task), so this cap keeps
            // slots free for POST /api/control/* and normal GETs. Shed immediately with
            // 503; SSE clients reconnect automatically (EventSource spec).
            guard activeSSECount < maxSSEConnections else {
                HTTPResponse.json(status: 503, body: Data(#"{"error":"sse_capacity_exceeded"}"#.utf8)).send(fd: fd)
                close(fd)
                return
            }
            activeSSECount += 1
            defer { activeSSECount -= 1 }
            await streamEvents(fd: fd)
            return
        }
        let response = await route(request)
        response.send(fd: fd)
        close(fd)
    }
}
