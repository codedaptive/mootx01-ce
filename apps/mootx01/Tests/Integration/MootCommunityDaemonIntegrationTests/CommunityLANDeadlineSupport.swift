import AriaMCP
import Darwin
import Foundation
import Testing
@testable import MootCommunityDaemon
import ServingLib

struct CommunityLANDeadlineFixture {
    let root: URL

    init(ids: [String]) throws {
        root = FileManager.default.temporaryDirectory.appendingPathComponent("lan-deadline-\(UUID())", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false)
        do {
            var ledger: [String: [String: Any]] = [:]
            for (index, id) in ids.enumerated() {
                ledger["req-\(index)"] = ["recordID": id, "destinationID": "personal/capture",
                                          "sensitivity": "normal", "exportEligible": true, "lanEligible": true]
            }
            try JSONSerialization.data(withJSONObject: ledger).write(to: root.appendingPathComponent("capture-ledger.json"))
        } catch {
            try? FileManager.default.removeItem(at: root)
            throw error
        }
    }

    func remove() {
        do { try FileManager.default.removeItem(at: root) }
        catch { Issue.record("Could not remove LAN fixture: \(error)") }
    }
}

func lanField(_ value: JSONValue, _ key: String) -> String? {
    guard case .object(let fields) = value, case .string(let text) = fields[key] else { return nil }
    return text
}

func lanConnect(_ port: UInt16, smallWindow: Bool = false) throws -> Int32 {
    let fd = try ManagerLaneDeadlineClient.connectClient(port, smallWindow: smallWindow)
    var timeout = timeval(tv_sec: 5, tv_usec: 0)
    guard setsockopt(fd, SOL_SOCKET, SO_SNDTIMEO, &timeout, socklen_t(MemoryLayout<timeval>.size)) == 0 else {
        close(fd)
        throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO)
    }
    return fd
}

func lanSend(_ fd: Int32, path: String, token: String) throws {
    let bytes = Array("GET \(path) HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer \(token)\r\nConnection: close\r\n\r\n".utf8)
    var sent = 0
    while sent < bytes.count {
        let count = bytes.withUnsafeBytes { send(fd, $0.baseAddress?.advanced(by: sent), bytes.count - sent, 0) }
        guard count > 0 else { throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO) }
        sent += count
    }
}

// A timeout is not EOF: callers must see a real zero-length read.
func lanReadToEOF(_ fd: Int32) throws -> Data {
    var data = Data()
    var buffer = [UInt8](repeating: 0, count: 16 * 1024)
    while true {
        let count = recv(fd, &buffer, buffer.count, 0)
        if count == 0 { return data }
        guard count > 0 else { throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO) }
        data.append(contentsOf: buffer.prefix(count))
    }
}

func lanGET(_ port: UInt16, path: String, token: String) throws -> (Int?, Data) {
    let fd = try lanConnect(port)
    defer { close(fd) }
    try lanSend(fd, path: path, token: token)
    let response = try lanReadToEOF(fd)
    let separator = Data("\r\n\r\n".utf8)
    guard let end = response.range(of: separator) else { return (nil, Data()) }
    let header = String(decoding: response[..<end.lowerBound], as: UTF8.self)
    let status = header.components(separatedBy: "\r\n").first?.split(separator: " ").dropFirst().first.flatMap { Int($0) }
    return (status, Data(response[end.upperBound...]))
}

// Wait for the server to start its answer without draining the receive window.
func lanAnswerStarted(_ fd: Int32) -> Bool {
    var event = pollfd(fd: fd, events: Int16(POLLIN), revents: 0)
    guard poll(&event, 1, 30_000) > 0, event.revents & Int16(POLLIN) != 0 else { return false }
    var byte: UInt8 = 0
    return recv(fd, &byte, 1, MSG_PEEK | MSG_DONTWAIT) > 0
}

func lanStopBounded(_ coordinator: CommunityLANCoordinator) async -> String? {
    let stream = AsyncStream<String?>.makeStream()
    Task { stream.continuation.yield(lanField(await coordinator.stop(), "outcome")) }
    let timer = Task {
        try? await Task.sleep(for: .seconds(5))
        if !Task.isCancelled { stream.continuation.yield(nil) }
    }
    var iterator = stream.stream.makeAsyncIterator()
    let result = await iterator.next() ?? nil
    timer.cancel()
    stream.continuation.finish()
    return result
}
