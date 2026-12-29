// QueuedResponseProtocol.swift
//
// The URLProtocol double that drives LiveDaemonClient without a network.
//
// Part of the Harness Memory Mode tests; the family and its coverage are
// described in HarnessMemoryTestsSupport.swift.

import Testing
import Foundation
@testable import MootInstallerCore

/// Mock URLProtocol that returns a queue of pre-baked HTTP responses and
/// records every JSON-RPC request body it receives.
/// Used to drive LiveDaemonClient through the v2 envelope without a live daemon.
final class QueuedResponseProtocol: URLProtocol, @unchecked Sendable {
    /// Shared queue of (statusCode, body) pairs consumed in FIFO order.
    nonisolated(unsafe) static var responseQueue: [(Int, Data)] = []
    /// Every request body received since the last `enqueue`, decoded as JSON.
    nonisolated(unsafe) static var recordedRequests: [[String: Any]] = []
    static let lock = NSLock()

    static func enqueue(_ pairs: [(Int, Data)]) {
        lock.lock(); defer { lock.unlock() }
        responseQueue = pairs
        recordedRequests = []
    }

    /// Tool name of a recorded request (`params.name`).
    static func toolName(of request: [String: Any]) -> String? {
        (request["params"] as? [String: Any])?["name"] as? String
    }

    /// Tool arguments of a recorded request (`params.arguments`).
    static func arguments(of request: [String: Any]) -> [String: Any] {
        (request["params"] as? [String: Any])?["arguments"] as? [String: Any] ?? [:]
    }

    /// Recorded requests for one tool, in order.
    static func requests(for tool: String) -> [[String: Any]] {
        lock.lock(); defer { lock.unlock() }
        return recordedRequests.filter { toolName(of: $0) == tool }
    }

    override class func canInit(with request: URLRequest) -> Bool { true }
    override class func canonicalRequest(for request: URLRequest) -> URLRequest { request }

    /// URLSession hands a URLProtocol the body as a stream, never as `httpBody`.
    private static func body(of request: URLRequest) -> Data? {
        if let body = request.httpBody { return body }
        guard let stream = request.httpBodyStream else { return nil }
        stream.open()
        defer { stream.close() }
        var data = Data()
        let bufferSize = 4096
        let buffer = UnsafeMutablePointer<UInt8>.allocate(capacity: bufferSize)
        defer { buffer.deallocate() }
        while stream.hasBytesAvailable {
            let read = stream.read(buffer, maxLength: bufferSize)
            if read <= 0 { break }
            data.append(buffer, count: read)
        }
        return data
    }

    override func startLoading() {
        QueuedResponseProtocol.lock.lock()
        if let body = QueuedResponseProtocol.body(of: request),
           let json = try? JSONSerialization.jsonObject(with: body) as? [String: Any] {
            QueuedResponseProtocol.recordedRequests.append(json)
        }
        let pair: (Int, Data)?
        if QueuedResponseProtocol.responseQueue.isEmpty {
            pair = nil
        } else {
            pair = QueuedResponseProtocol.responseQueue.removeFirst()
        }
        QueuedResponseProtocol.lock.unlock()

        let (code, body) = pair ?? (500, Data())
        let resp = HTTPURLResponse(
            url: request.url!, statusCode: code, httpVersion: nil,
            headerFields: ["Content-Type": "application/json"]
        )!
        client?.urlProtocol(self, didReceive: resp, cacheStoragePolicy: .notAllowed)
        client?.urlProtocol(self, didLoad: body)
        client?.urlProtocolDidFinishLoading(self)
    }
    override func stopLoading() {}
}
