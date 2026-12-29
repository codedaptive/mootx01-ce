// CommunityResidentHostedEstatesWire.swift
//
// Raw HTTP/1.1 exchange with the resident and the request texts the tests send.
// Shared by the CommunityResidentHostedEstatesTests files.

#if canImport(Security)
import Testing
import Foundation
#if canImport(Darwin)
import Darwin
#endif
import GeniusLocusKit
import AriaResident
import MootDaemonProvider
@testable import AriaMCP
@testable import MootCommunityDaemon
import ServingLib

// MARK: - Wire

/// Blocking HTTP/1.1 exchange with 127.0.0.1: write `raw`, then read until the server
/// closes the connection. Nil when the connection or the write fails.
private func blockingExchange(port: UInt16, raw: String) -> String? {
    let fd = socket(AF_INET, SOCK_STREAM, 0)
    guard fd >= 0 else { return nil }
    defer { close(fd) }
    #if canImport(Darwin)
    // A server that closes early must not raise SIGPIPE into the test process.
    var noSigPipe: Int32 = 1
    setsockopt(fd, SOL_SOCKET, SO_NOSIGPIPE, &noSigPipe, socklen_t(MemoryLayout<Int32>.size))
    #endif
    var addr = sockaddr_in()
    addr.sin_family = sa_family_t(AF_INET)
    addr.sin_port = port.bigEndian
    addr.sin_addr.s_addr = inet_addr("127.0.0.1")
    let connected = withUnsafePointer(to: &addr) { pointer in
        pointer.withMemoryRebound(to: sockaddr.self, capacity: 1) {
            connect(fd, $0, socklen_t(MemoryLayout<sockaddr_in>.size))
        }
    }
    guard connected == 0 else { return nil }
    // The server's own read timeout is 30 s. A shorter client timeout would turn a
    // slow scheduling window into a false failure.
    var timeout = timeval(tv_sec: 30, tv_usec: 0)
    setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &timeout, socklen_t(MemoryLayout<timeval>.size))
    let bytes = Array(raw.utf8)
    var sent = 0
    while sent < bytes.count {
        let written = bytes[sent...].withUnsafeBufferPointer { write(fd, $0.baseAddress, $0.count) }
        guard written > 0 else { return nil }
        sent += written
    }
    var reply = Data()
    var chunk = [UInt8](repeating: 0, count: 16 * 1024)
    let capacity = chunk.count
    while true {
        let count = read(fd, &chunk, capacity)
        if count <= 0 { break }
        reply.append(contentsOf: chunk[0..<count])
    }
    return String(data: reply, encoding: .utf8)
}

/// The exchange as a detached async call. Its blocking socket operations occupy
/// a cooperative-pool thread until the reply arrives or the socket times out.
func exchange(port: UInt16, raw: String) async -> String? {
    await Task.detached { blockingExchange(port: port, raw: raw) }.value
}

/// An HTTP/1.1 request as the client writes it, with Content-Length derived from the body.
private func rawRequest(
    method: String,
    target: String,
    headers: [(String, String)],
    body: String = ""
) -> String {
    var text = "\(method) \(target) HTTP/1.1\r\nHost: 127.0.0.1\r\n"
    for (name, value) in headers { text += "\(name): \(value)\r\n" }
    text += "Content-Length: \(body.utf8.count)\r\n\r\n\(body)"
    return text
}

func firstPartyRequest(session: HostedSession, sequence: UInt64, body: String) -> String {
    let mac = FirstPartyAuthProtocol.requestMAC(
        sessionKey: session.sessionKey,
        sessionIdentifier: session.sessionIdentifier,
        sequence: sequence,
        method: FirstPartyAuthProtocol.requestMethod,
        path: ServingProfile.mootx01.requestPath,
        contentType: FirstPartyAuthProtocol.contentType,
        body: Data(body.utf8),
        profile: .mootx01
    )
    return rawRequest(
        method: FirstPartyAuthProtocol.requestMethod,
        target: ServingProfile.mootx01.requestPath,
        headers: [
            ("Content-Type", FirstPartyAuthProtocol.contentType),
            ("Authorization", "\(ServingProfile.mootx01.authorizationScheme) "
                + FirstPartyAuthProtocol.base64URLEncode(session.sessionIdentifier)),
            (ServingProfile.mootx01.sequenceHeaderWireName, String(sequence)),
            (ServingProfile.mootx01.requestMACHeaderWireName, FirstPartyAuthProtocol.base64URLEncode(mac)),
        ],
        body: body
    )
}

/// GET /api/admin/estates on the plain lane of the server at `port`.
func adminEstatesRequest() -> String {
    rawRequest(method: "GET", target: "/api/admin/estates", headers: [("Content-Type", "application/json")])
}
#endif
