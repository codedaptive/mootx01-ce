// HTTPRequestGateTestsHelpers.swift
//
// Fixtures and assertions shared by the end-to-end request-gate vectors in
// HTTPRequestGateTests.swift and HTTPRequestGateTests+Boundary.swift.

import Testing
import Foundation
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - Fixtures

/// Bearer token for the control vectors. The listener rejects tokens shorter than
/// 16 characters, so this is a full-length value.
let gateToken = "0123456789abcdef0123456789abcdef"

/// Start a ResidentHost on an OS-assigned port with a temp store. Same setup as
/// httpReadAPIMakeStartedHost (HTTPReadAPITestsHelpers.swift), without the seed
/// (no vector reads store data).
func gateStartHost() async throws -> (host: ResidentHost, port: UInt16) {
    let estates = integrationTempEstatesDir(tag: "mm-gate-estates")
    let cfg = ResidentHostConfig(
        manager: ManagerConfig(storeURL: integrationTempStoreURL(tag: "moot-mgr-gate"), retentionWindow: 1000),
        httpPort: 0,                       // OS-assigned
        controlToken: gateToken,
        controlSocketPath: integrationTempSocketPath(tag: "mm-gate"),
        estatesDirectory: estates,
        estateKeyService: testEstateKeyService(for: estates),
        postureSource: .defaultEstate
    )
    let host = makeTestHost(config: cfg, startInstant: Date(timeIntervalSince1970: 1000),
                            clock: { Date(timeIntervalSince1970: 2000) })
    try await startTestHost(host)
    let port = await host.boundHTTPPort()
    return (host, port)
}

/// Exact request bytes. The caller owns every header, including Host and
/// Content-Length, so a vector can name a value the shared client would overwrite.
/// No Content-Length is added here. A vector whose declared length differs from its
/// body (T9 through T12) must be able to state that mismatch on the wire.
func gateRequest(
    _ method: String,
    _ path: String,
    headers: [(String, String)] = [],
    body: [UInt8] = []
) -> [UInt8] {
    var head = "\(method) \(path) HTTP/1.1\r\n"
    for (name, value) in headers { head += "\(name): \(value)\r\n" }
    head += "\r\n"
    return Array(head.utf8) + body
}

/// The Host header naming the bound loopback listener. The gate accepts it.
func gateLoopbackHost(_ port: UInt16) -> (String, String) {
    ("Host", "127.0.0.1:\(port)")
}

/// The Origin header naming the bound loopback listener. The gate accepts it.
func gateLoopbackOrigin(_ port: UInt16) -> (String, String) {
    ("Origin", "http://127.0.0.1:\(port)")
}

/// The bearer token header for the control vectors.
let gateAuth: (String, String) = ("Authorization", "Bearer \(gateToken)")

// MARK: - Assertions

/// Assert a gate rejection: the status, the exact JSON error body, and no CORS grant.
func expectRejection(
    _ r: GateReply,
    status: Int,
    error: String,
    vector: String,
    sourceLocation: SourceLocation = #_sourceLocation
) {
    #expect(r.status == status,
            "\(vector): status \(r.status), want \(status); body=\(r.body) readErrno=\(r.readErrno)",
            sourceLocation: sourceLocation)
    #expect(r.body == "{\"error\":\"\(error)\"}",
            "\(vector): body \(r.body)",
            sourceLocation: sourceLocation)
    #expect(!r.hasHeader("access-control-allow-origin"),
            "\(vector): Access-Control-Allow-Origin must never be emitted",
            sourceLocation: sourceLocation)
}

/// Assert a served 200 that still carries no CORS grant.
func expectServedWithoutCORS(
    _ r: GateReply,
    vector: String,
    sourceLocation: SourceLocation = #_sourceLocation
) {
    #expect(r.status == 200,
            "\(vector): status \(r.status), want 200; body=\(r.body) readErrno=\(r.readErrno)",
            sourceLocation: sourceLocation)
    #expect(!r.hasHeader("access-control-allow-origin"),
            "\(vector): Access-Control-Allow-Origin must never be emitted",
            sourceLocation: sourceLocation)
}

/// Body for the short-body vectors: declared Content-Length 10, four bytes sent.
let shortBody: [UInt8] = Array("{\"se".utf8)

/// Body for the oversize vector: 70000 bytes, above the 64 KiB cap.
let oversizeBody = [UInt8](repeating: UInt8(ascii: "a"), count: 70_000)
