// send(port:raw:): the raw loopback client FirstPartyHTTPLaneTests and
// FirstPartyLaneSeparationTests share. It writes the bytes as given and reads the
// whole response.

import Foundation
import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// Send raw bytes to 127.0.0.1:`port` and read the whole response; nil when the
/// connection or the write fails.
func send(port: UInt16, raw: String) -> String? {
    let fd = socket(AF_INET, SOCK_STREAM, 0)
    guard fd >= 0 else { return nil }
    defer { close(fd) }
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
    // The server closes after one response, so the loop below ends at EOF. 30 s
    // matches the server's own read timeout (HTTPServer+ReadRawRequest.swift); a
    // shorter client timeout under parallel test load returns an empty response
    // before the server's Task gets a slot, and a status assertion then fails falsely.
    var tv = timeval(tv_sec: 30, tv_usec: 0)
    setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &tv, socklen_t(MemoryLayout<timeval>.size))
    guard POSIXSocket.sendAll(fd, Data(raw.utf8)) else { return nil }
    var out = Data()
    while let chunk = POSIXSocket.recv(fd, max: 16 * 1024), !chunk.isEmpty {
        out.append(chunk)
    }
    return String(data: out, encoding: .utf8)
}
