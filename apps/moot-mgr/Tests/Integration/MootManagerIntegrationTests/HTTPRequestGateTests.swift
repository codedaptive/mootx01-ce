// Test file over 150 lines: one suite's T1-T14 vectors (small-files rule 4 allows tests to 300).
// HTTPRequestGateTests.swift
//
// End-to-end vectors for the request gate in contract loopback-consumers
// (docs/reference/LOOPBACKHTTP_SPEC.md §6 and §7). Every request read off the
// moot-mgr HTTP listener passes these checks, in this order, before routing and
// before the SSE upgrade, for every method:
//
//   1. Host present and non-empty after trimming SP/HTAB, and not a loopback host
//        -> 421 {"error":"misdirected_request"}
//   2. Origin present and non-empty after trimming SP/HTAB, and not a loopback origin
//        -> 403 {"error":"forbidden_origin"}
//   3. Declared Content-Length above the body actually read (cap or early EOF)
//        -> 413 {"error":"payload_too_large"}
//
// The gate never emits Access-Control-Allow-Origin. The T1-T14 vectors
// assert that header is absent, alongside status and exact JSON body.
//
// Before the gate, a head whose header name is not an RFC 9110 token gets no
// response and the connection closes, because LoopbackHTTP's read returns nil.
//
// WHY A RAW SOCKET: LoopbackHTTPTestClient always writes its own
// `Host: 127.0.0.1:<port>` and a correct Content-Length, so it cannot express a
// non-loopback Host, a cross-origin Origin on a control POST, or a declared length
// that differs from the body. The helper in gateExchange.swift writes exactly the bytes a
// vector names, then half-closes the write side. The half-close matters for the
// short-body vectors: the server's body read sees EOF at once instead of waiting
// out its 30 s read timeout.
//
// WHY A RESET IS RECORDED, NOT ASSUMED AWAY: the 70000-byte vector (T10) sends more
// body than the 64 KiB cap reads. The server replies 413 and then closes with
// request bytes still unread, so the kernel may send RST after the reply. The
// helper keeps every byte received before the reset and records the errno. A
// failure message then shows whether the reply was lost (status -1, ECONNRESET)
// or the status itself was wrong.
//
// The Origin and Host predicate tables, which open no socket, are in the unit
// target's HTTPRequestGateTests.swift.

import Testing
import Foundation
@testable import MootManager
@testable import MootManagerTestSupport

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

// MARK: - End-to-end vectors T1-T14

@Suite("HTTP request gate — loopback consumers (contract T1-T14)")
struct HTTPRequestGateTests {

    @Test("T1: GET /api/server with Host evil.example.com is refused 421 misdirected_request")
    func t01GetCrossOriginHostIs421() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }

        let reply = try await gateExchange(port: port, request: gateRequest(
            "GET", "/api/server",
            headers: [("Host", "evil.example.com")]))
        expectRejection(reply, status: 421, error: "misdirected_request", vector: "T1")
    }

    @Test("T2: POST /api/control/monitoring/on with Host evil.example.com (valid token, loopback Origin) is 421")
    func t02ControlPostCrossOriginHostIs421() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }

        let reply = try await gateExchange(port: port, request: gateRequest(
            "POST", "/api/control/monitoring/on",
            headers: [
                ("Host", "evil.example.com"),
                gateAuth,
                gateLoopbackOrigin(port),
                ("Content-Length", "0"),
            ]))
        expectRejection(reply, status: 421, error: "misdirected_request", vector: "T2")
    }

    @Test("T3: PUT /anything with Host evil.example.com is refused 421, not 404")
    func t03PutCrossOriginHostIs421() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }

        let reply = try await gateExchange(port: port, request: gateRequest(
            "PUT", "/anything",
            headers: [("Host", "evil.example.com"), ("Content-Length", "0")]))
        expectRejection(reply, status: 421, error: "misdirected_request", vector: "T3")
    }

    @Test("T4: GET /api/server with loopback Host and Origin http://evil.example.com is 403 forbidden_origin")
    func t04GetCrossOriginOriginIs403() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }

        let reply = try await gateExchange(port: port, request: gateRequest(
            "GET", "/api/server",
            headers: [gateLoopbackHost(port), ("Origin", "http://evil.example.com")]))
        expectRejection(reply, status: 403, error: "forbidden_origin", vector: "T4")
    }

    @Test("T5: GET / (static dashboard) with Origin http://evil.example.com is 403 forbidden_origin")
    func t05StaticGetCrossOriginOriginIs403() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }

        let reply = try await gateExchange(port: port, request: gateRequest(
            "GET", "/",
            headers: [gateLoopbackHost(port), ("Origin", "http://evil.example.com")]))
        expectRejection(reply, status: 403, error: "forbidden_origin", vector: "T5")
    }

    @Test("T6: POST /api/control/monitoring/on with Origin http://evil.example.com is 403 forbidden_origin")
    func t06ControlPostCrossOriginOriginIs403() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }

        // No bearer token: the Origin gate must answer before the token is examined.
        let reply = try await gateExchange(port: port, request: gateRequest(
            "POST", "/api/control/monitoring/on",
            headers: [
                gateLoopbackHost(port),
                ("Origin", "http://evil.example.com"),
                ("Content-Length", "0"),
            ]))
        expectRejection(reply, status: 403, error: "forbidden_origin", vector: "T6")
    }

    @Test("T7: POST /api/nope with Origin http://evil.example.com is 403, not 404")
    func t07UnknownPostCrossOriginOriginIs403() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }

        let reply = try await gateExchange(port: port, request: gateRequest(
            "POST", "/api/nope",
            headers: [
                gateLoopbackHost(port),
                ("Origin", "http://evil.example.com"),
                ("Content-Length", "0"),
            ]))
        expectRejection(reply, status: 403, error: "forbidden_origin", vector: "T7")
    }

    @Test("T8: GET /api/server with Host [::1]evil is 421 (suffix must be exactly nothing or :digits)")
    func t08IPv6PrefixSpoofHostIs421() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }

        let reply = try await gateExchange(port: port, request: gateRequest(
            "GET", "/api/server",
            headers: [("Host", "[::1]evil")]))
        expectRejection(reply, status: 421, error: "misdirected_request", vector: "T8")
    }

    @Test("T9: POST /api/control/retention with Content-Length 10 and a 4-byte body then EOF is 413 payload_too_large")
    func t09ShortBodyIs413() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }

        let reply = try await gateExchange(port: port, request: gateRequest(
            "POST", "/api/control/retention",
            headers: [
                gateLoopbackHost(port),
                gateAuth,
                ("Content-Length", "10"),
            ],
            body: shortBody))
        expectRejection(reply, status: 413, error: "payload_too_large", vector: "T9")
    }

    @Test("T10: POST /api/control/retention with Content-Length 70000 (above the 64 KiB cap) is 413 payload_too_large")
    func t10OversizeBodyIs413() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }

        // The server reads at most 64 KiB and then replies. It may close with the
        // rest of the body unread, which can reset the connection after the reply.
        // The helper keeps the bytes received before any reset, so a lost reply
        // shows up as status -1 with readErrno set in the message.
        let reply = try await gateExchange(port: port, request: gateRequest(
            "POST", "/api/control/retention",
            headers: [
                gateLoopbackHost(port),
                gateAuth,
                ("Content-Length", "70000"),
            ],
            body: oversizeBody))
        expectRejection(reply, status: 413, error: "payload_too_large", vector: "T10")
    }

    @Test("T11 (order pin): Host evil.example.com + Origin evil + truncated body is 421, Host before Origin and body")
    func t11HostBeforeOriginAndBody() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }

        let reply = try await gateExchange(port: port, request: gateRequest(
            "POST", "/api/control/retention",
            headers: [
                ("Host", "evil.example.com"),
                ("Origin", "http://evil.example.com"),
                gateAuth,
                ("Content-Length", "10"),
            ],
            body: shortBody))
        expectRejection(reply, status: 421, error: "misdirected_request", vector: "T11")
    }

    @Test("T12 (order pin): Origin evil.example.com + truncated body + loopback Host is 403, Origin before body")
    func t12OriginBeforeBody() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }

        let reply = try await gateExchange(port: port, request: gateRequest(
            "POST", "/api/control/retention",
            headers: [
                gateLoopbackHost(port),
                ("Origin", "http://evil.example.com"),
                gateAuth,
                ("Content-Length", "10"),
            ],
            body: shortBody))
        expectRejection(reply, status: 403, error: "forbidden_origin", vector: "T12")
    }

    @Test("T13: GET /api/server with loopback Host and loopback Origin is 200, with no Access-Control-Allow-Origin")
    func t13LoopbackHostAndOriginIs200() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }

        let reply = try await gateExchange(port: port, request: gateRequest(
            "GET", "/api/server",
            headers: [gateLoopbackHost(port), gateLoopbackOrigin(port)]))
        expectServedWithoutCORS(reply, vector: "T13")
    }

    @Test("T14a: GET /api/events?stream=1 with Host evil.example.com is 421 before the SSE upgrade")
    func t14aSSEHostIs421BeforeUpgrade() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }

        let reply = try await gateExchange(port: port, request: gateRequest(
            "GET", "/api/events?stream=1",
            headers: [("Host", "evil.example.com")]))
        expectRejection(reply, status: 421, error: "misdirected_request", vector: "T14a")
        #expect(!reply.headerBlock.lowercased().contains("text/event-stream"),
                "T14a: the SSE upgrade headers were written before the gate fired")
    }

    @Test("T14b: GET /api/events?stream=1 with loopback Host and Origin evil.example.com is 403 forbidden_origin")
    func t14bSSEOriginIs403() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }

        let reply = try await gateExchange(port: port, request: gateRequest(
            "GET", "/api/events?stream=1",
            headers: [gateLoopbackHost(port), ("Origin", "http://evil.example.com")]))
        expectRejection(reply, status: 403, error: "forbidden_origin", vector: "T14b")
    }

    /// A complete body at the cap is not rejected for size (MOOT_MGR_SPEC lines 989–990).
    @Test func declaredLengthAtExactlyTheCapIsNotRefused() async throws {
        let (host, port) = try await gateStartHost()
        defer { Task { await host.stop() } }
        let reply = try await gateExchange(port: port, request: gateRequest(
            "POST", "/api/control/retention",
            headers: [gateLoopbackHost(port), gateAuth, ("Content-Type", "application/json"),
                      ("Content-Length", "65536")],
            body: [UInt8](repeating: 32, count: 65_536)))
        #expect(reply.status != 413)
        #expect(!reply.body.contains("payload_too_large"))
        #expect(!reply.hasHeader("access-control-allow-origin"))
    }
}
