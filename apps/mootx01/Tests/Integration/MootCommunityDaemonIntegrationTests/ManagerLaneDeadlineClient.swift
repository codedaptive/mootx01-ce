// A live SCRAM client and small-window sockets for the manager lane's stalled-response test.
import Darwin
import Foundation
import Testing
@testable import MootCommunityDaemon

enum ManagerLaneDeadlineClient {
    static let clientNonce = "AQEBAQEBAQEBAQEBAQEBAQEB"

    static func sessionToken(_ gate: ManagerLaneGate) async throws -> String {
        let password = "manager-password-for-integration-test"
        let salt = Data(repeating: 7, count: 16)
        let verifier = try #require(ManagerLaneSCRAM.makeVerifier(password: password, salt: salt, iterations: 1))
        let code = try await gate.openSetupWindow()
        try await gate.setVerifier(code: code, salt: salt, iterations: 1,
                                   storedKey: verifier.storedKey, serverKey: verifier.serverKey)
        let first = try await gate.startExchange(clientFirst: "n,,n=,r=\(clientNonce)")
        let noncePart = try #require(first.serverFirst.split(separator: ",").first)
        let withoutProof = "c=biws,\(noncePart)"
        let auth = Data("n=,r=\(clientNonce),\(first.serverFirst),\(withoutProof)".utf8)
        let salted = try #require(ManagerLaneKDF.derive(password: ManagerLaneKDF.normalize(password), salt: salt, iterations: 1))
        let keys = try #require(ManagerLaneSCRAM.keys(saltedPassword: salted))
        let proof = try #require(ManagerLaneSCRAM.clientProof(clientKey: keys.clientKey, storedKey: keys.storedKey, authMessage: auth))
        return try await gate.finishExchange(exchange: first.exchange,
            clientFinal: "\(withoutProof),p=\(proof.base64EncodedString())").token
    }

    static func connectClient(_ port: UInt16, smallWindow: Bool = false) throws -> Int32 {
        let fd = socket(AF_INET, SOCK_STREAM, 0)
        guard fd >= 0 else { throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO) }
        do {
            var noSignal: Int32 = 1
            try #require(setsockopt(fd, SOL_SOCKET, SO_NOSIGPIPE, &noSignal, socklen_t(MemoryLayout<Int32>.size)) == 0)
            if smallWindow {
                var size: Int32 = 4096
                try #require(setsockopt(fd, SOL_SOCKET, SO_RCVBUF, &size, socklen_t(MemoryLayout<Int32>.size)) == 0)
            }
            var timeout = timeval(tv_sec: 5, tv_usec: 0)
            try #require(setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &timeout, socklen_t(MemoryLayout<timeval>.size)) == 0)
            var address = sockaddr_in()
            address.sin_len = UInt8(MemoryLayout<sockaddr_in>.size)
            address.sin_family = sa_family_t(AF_INET)
            address.sin_port = port.bigEndian
            address.sin_addr.s_addr = inet_addr("127.0.0.1")
            let result = withUnsafePointer(to: &address) {
                $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                    connect(fd, $0, socklen_t(MemoryLayout<sockaddr_in>.size))
                }
            }
            try #require(result == 0)
            return fd
        } catch {
            close(fd)
            throw error
        }
    }

    static func sendRequest(_ fd: Int32, token: String? = nil) throws {
        let authorization = token.map { "Authorization: Bearer \($0)\r\n" } ?? ""
        let bytes = Array("GET /api/lattice HTTP/1.1\r\nHost: localhost\r\n\(authorization)\r\n".utf8)
        let written = bytes.withUnsafeBytes { send(fd, $0.baseAddress, $0.count, 0) }
        try #require(written == bytes.count)
    }

    static func readToEnd(_ fd: Int32) throws -> Data {
        var result = Data()
        var buffer = [UInt8](repeating: 0, count: 16 * 1024)
        while true {
            let count = recv(fd, &buffer, buffer.count, 0)
            if count == 0 { return result }
            if count < 0 {
                if errno == ECONNRESET || errno == ECONNABORTED || errno == EPIPE { return result }
                throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO)
            }
            result.append(contentsOf: buffer.prefix(count))
        }
    }

    /// Waits until all 16 slots are free, so no stalled connection is still being written.
    /// Each try opens 16 idle connections, then a probe; the probe's 503 means the lane has
    /// decided every idle connection, so an empty answer marks an admitted one and a 503 a
    /// refused one. True once all 16 are admitted; false after 60 seconds.
    static func waitForAllSlots(_ port: UInt16) async throws -> Bool {
        let guardTime = ProcessInfo.processInfo.systemUptime + 60
        while ProcessInfo.processInfo.systemUptime < guardTime {
            let allAdmitted = try { () throws -> Bool in
                var idle: [Int32] = []
                defer { idle.forEach { close($0) } }
                for _ in 0..<16 { idle.append(try connectClient(port)) }
                guard try probe(port).hasPrefix("HTTP/1.1 503 ") else { return false }
                var admitted = 0
                for fd in idle {
                    _ = shutdown(fd, SHUT_WR)
                    let response = try readToEnd(fd)
                    if response.isEmpty { admitted += 1 }
                    else { try #require(String(decoding: response, as: UTF8.self).hasPrefix("HTTP/1.1 503 ")) }
                }
                return admitted == 16
            }()
            if allAdmitted { return true }
            try await Task.sleep(for: .milliseconds(100))
        }
        return false
    }

    static func probe(_ port: UInt16) throws -> String {
        let fd = try connectClient(port)
        defer { close(fd) }
        try sendRequest(fd)
        return String(decoding: try readToEnd(fd), as: UTF8.self)
    }
}
