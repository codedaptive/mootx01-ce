// httpGET.swift
//
// The synchronous HTTP GET client the CommunityLANTests files read the LAN listener with.

import Testing
import Foundation
@testable import MootCommunityDaemon
import AriaMCP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

// MARK: - Synchronous HTTP helper

/// Perform a synchronous HTTP GET.
/// Called from async test bodies; the blocking syscalls occupy the calling
/// cooperative-pool thread until the exchange completes or the socket times out.
func httpGET(url: String, token: String? = nil) throws -> (Int, Data) {
    guard let parsed = URL(string: url),
          let host = parsed.host,
          let port = parsed.port else {
        throw NSError(domain: "LANTest", code: 1,
                      userInfo: [NSLocalizedDescriptionKey: "Bad URL: \(url)"])
    }

    let fd = socket(AF_INET, SOCK_STREAM, 0)
    guard fd >= 0 else { throw NSError(domain: "POSIX", code: Int(errno)) }
    defer { close(fd) }

    // Three-second timeout so a test does not hang indefinitely if the server is slow.
    var tv = timeval(tv_sec: 3, tv_usec: 0)
    setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &tv, socklen_t(MemoryLayout<timeval>.size))
    setsockopt(fd, SOL_SOCKET, SO_SNDTIMEO, &tv, socklen_t(MemoryLayout<timeval>.size))

    var addr = sockaddr_in()
    addr.sin_family = sa_family_t(AF_INET)
    addr.sin_port = UInt16(port).bigEndian
    inet_pton(AF_INET, host, &addr.sin_addr)

    let connectResult = withUnsafePointer(to: &addr) { p in
        p.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
            connect(fd, sa, socklen_t(MemoryLayout<sockaddr_in>.size))
        }
    }
    guard connectResult == 0 else {
        throw NSError(domain: "POSIX", code: Int(errno),
                      userInfo: [NSLocalizedDescriptionKey: "connect failed errno=\(errno)"])
    }

    let path = parsed.path.isEmpty ? "/" : parsed.path
    var req = "GET \(path) HTTP/1.1\r\nHost: \(host)\r\nConnection: close\r\n"
    if let t = token { req += "Authorization: Bearer \(t)\r\n" }
    req += "\r\n"

    let reqData = Data(req.utf8)
    var sent = 0
    while sent < reqData.count {
        let n = reqData.withUnsafeBytes { ptr in
            write(fd, ptr.baseAddress!.advanced(by: sent), reqData.count - sent)
        }
        guard n > 0 else {
            throw NSError(domain: "POSIX", code: Int(errno),
                          userInfo: [NSLocalizedDescriptionKey: "write failed"])
        }
        sent += n
    }

    var response = Data()
    while true {
        var buf = [UInt8](repeating: 0, count: 4096)
        let n = buf.withUnsafeMutableBytes { read(fd, $0.baseAddress, 4096) }
        if n <= 0 { break }
        response.append(contentsOf: buf[0..<n])
    }

    guard let responseText = String(data: response, encoding: .utf8),
          let firstLine = responseText.components(separatedBy: "\r\n").first else {
        throw NSError(domain: "LANTest", code: 2,
                      userInfo: [NSLocalizedDescriptionKey: "empty response"])
    }
    let parts = firstLine.split(separator: " ")
    guard parts.count >= 2, let status = Int(parts[1]) else {
        throw NSError(domain: "LANTest", code: 3,
                      userInfo: [NSLocalizedDescriptionKey: "bad status: \(firstLine)"])
    }

    let bodyData: Data
    if let sepRange = response.range(of: Data("\r\n\r\n".utf8)) {
        bodyData = Data(response[sepRange.upperBound...])
    } else {
        bodyData = Data()
    }
    return (status, bodyData)
}
