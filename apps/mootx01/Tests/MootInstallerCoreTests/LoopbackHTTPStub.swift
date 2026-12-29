// LoopbackHTTPStub.swift
//
// MootInstallerCoreTests: an in-process loopback HTTP server that
// BotLinkExecTests points the exec'd mootx01-botLink binary at.

import Foundation

/// Minimal in-process loopback HTTP stub: accepts connections on an
/// ephemeral 127.0.0.1 port, answers every HTTP POST with the canned
/// JSON-RPC response, and counts POSTs. Probe connections (connect +
/// close, no bytes) are served and NOT counted — only parsed HTTP
/// requests count, so `postCount == 0` genuinely means "the stub server
/// saw zero requests".
final class LoopbackHTTPStub: @unchecked Sendable {
    private let serverSocket: Int32
    let port: Int
    private let responseBody: String
    private let lock = NSLock()
    private var posts = 0

    var postCount: Int {
        lock.withLock { posts }
    }

    init(responseBody: String) throws {
        self.responseBody = responseBody
        // Locals throughout — the withUnsafePointer closures must not
        // capture self before all stored properties are initialized.
        let sock = socket(AF_INET, SOCK_STREAM, 0)
        precondition(sock >= 0, "socket() failed")
        var yes: Int32 = 1
        setsockopt(sock, SOL_SOCKET, SO_REUSEADDR, &yes, socklen_t(MemoryLayout<Int32>.size))

        var addr = sockaddr_in()
        addr.sin_family = sa_family_t(AF_INET)
        addr.sin_port = 0 // ephemeral
        addr.sin_addr.s_addr = 0x0100007F // 127.0.0.1 (host little-endian)
        let bindResult = withUnsafePointer(to: &addr) { ptr in
            ptr.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                bind(sock, $0, socklen_t(MemoryLayout<sockaddr_in>.size))
            }
        }
        precondition(bindResult == 0, "bind() failed")
        listen(sock, 8)

        var bound = sockaddr_in()
        var len = socklen_t(MemoryLayout<sockaddr_in>.size)
        withUnsafeMutablePointer(to: &bound) { ptr in
            ptr.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                _ = getsockname(sock, $0, &len)
            }
        }
        serverSocket = sock
        port = Int(UInt16(bigEndian: bound.sin_port))

        let thread = Thread { [weak self] in self?.acceptLoop() }
        thread.name = "bl1-http-stub"
        thread.start()
    }

    func stop() {
        close(serverSocket)
    }

    private func acceptLoop() {
        while true {
            let client = accept(serverSocket, nil, nil)
            guard client >= 0 else { return } // server socket closed → done
            // 5 s receive timeout so a wedged peer cannot hang the test run.
            var tv = timeval(tv_sec: 5, tv_usec: 0)
            setsockopt(client, SOL_SOCKET, SO_RCVTIMEO, &tv, socklen_t(MemoryLayout<timeval>.size))
            handle(client: client)
            close(client)
        }
    }

    private func handle(client: Int32) {
        var request = Data()
        var buf = [UInt8](repeating: 0, count: 4096)
        // Read until the header terminator, then drain the declared body.
        while !request.contains5CRLFCRLF() {
            let n = recv(client, &buf, buf.count, 0)
            if n <= 0 { return } // probe connection or peer error: not a POST
            request.append(contentsOf: buf[0..<n])
        }
        let headerText = String(decoding: request, as: UTF8.self)
        var bodyExpected = 0
        for line in headerText.split(separator: "\r\n") {
            if line.lowercased().hasPrefix("content-length:") {
                bodyExpected = Int(line.split(separator: ":")[1].trimmingCharacters(in: .whitespaces)) ?? 0
            }
        }
        if let headerEnd = headerText.range(of: "\r\n\r\n") {
            var bodyGot = headerText[headerEnd.upperBound...].utf8.count
            while bodyGot < bodyExpected {
                let n = recv(client, &buf, buf.count, 0)
                if n <= 0 { break }
                bodyGot += n
            }
        }
        lock.withLock { posts += 1 }
        let body = Data(responseBody.utf8)
        let head = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: \(body.count)\r\nConnection: close\r\n\r\n"
        var out = Data(head.utf8)
        out.append(body)
        out.withUnsafeBytes { raw in
            _ = send(client, raw.baseAddress, raw.count, 0)
        }
    }
}

private extension Data {
    /// True when the buffer contains the HTTP header terminator CRLFCRLF.
    func contains5CRLFCRLF() -> Bool {
        guard count >= 4 else { return false }
        let terminator: [UInt8] = [0x0D, 0x0A, 0x0D, 0x0A]
        return firstRange(of: Data(terminator)) != nil
    }
}
