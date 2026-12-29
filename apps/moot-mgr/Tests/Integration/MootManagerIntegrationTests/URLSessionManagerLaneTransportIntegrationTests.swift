// Joins the production URLSessionManagerLaneTransport with a real loopback TCP peer.
// MOOT_MGR_SPEC §14/§17.1 and INTERFACE: accept 16 KiB, refuse any larger reply,
// whether announced by Content-Length or received with unknown decoded length.
import Foundation
import Network
import Synchronization
import Testing
@testable import MootManager

@Suite("URLSessionManagerLaneTransport joins a loopback socket with the 16 KiB reply cap")
struct URLSessionManagerLaneTransportIntegrationTests {
    @Test func realLoopbackRepliesEnforceSixteenKiBBoundary() async throws {
        let acceptedBody = Data(repeating: 0x61, count: 16_384)
        let oversizedBody = Data(repeating: 0x61, count: 16_385)
        let replies: [(head: String, body: Data, accepted: Bool)] = [
            ("Content-Length: 16384\r\n", acceptedBody, true),
            ("Content-Length: 16385\r\n", oversizedBody, false),
            // 0x4001 = 16385 decoded bytes. Chunk framing is not reply-body data.
            ("Transfer-Encoding: chunked\r\n",
             Data("4001\r\n".utf8) + oversizedBody + Data("\r\n0\r\n\r\n".utf8), false),
        ]
        for reply in replies {
            let bytes = Data(("HTTP/1.1 200 OK\r\nConnection: close\r\n" + reply.head + "\r\n").utf8) + reply.body
            let peer = try ManagerLaneLoopbackReplyPeer(reply: bytes)
            defer { peer.stop() }
            let port = try await peer.start()
            let request = ManagerLaneHTTPRequest(port: port, path: "/manager/auth/start", headers: [:], body: Data())
            if reply.accepted {
                let response = try await URLSessionManagerLaneTransport().send(request)
                #expect(response.status == 200)
                #expect(response.body == acceptedBody)
            } else {
                await #expect(throws: ManagerLaneReplyCap.TooLarge()) {
                    try await URLSessionManagerLaneTransport().send(request)
                }
            }
        }
    }
}

// Only the HTTP peer is a fixture: no port reader, URLProtocol, session delegate,
// transport or cap collector is replaced. Port zero avoids a reserved/global port.
private final class ManagerLaneLoopbackReplyPeer: Sendable {
    private let listener: NWListener
    private let queue = DispatchQueue(label: "manager-lane-reply-fixture")
    private let connections = Mutex<[NWConnection]>([])
    private let reply: Data

    init(reply: Data) throws {
        let parameters = NWParameters.tcp
        parameters.requiredLocalEndpoint = .hostPort(host: "127.0.0.1", port: .any)
        listener = try NWListener(using: parameters)
        self.reply = reply
    }

    func start() async throws -> UInt16 {
        try await withCheckedThrowingContinuation { (continuation: CheckedContinuation<UInt16, any Error>) in
            let pending = Mutex<CheckedContinuation<UInt16, any Error>?>(continuation)
            listener.stateUpdateHandler = { [listener] state in
                switch state {
                case .ready:
                    let next = pending.withLock { value in
                        defer { value = nil }
                        return value
                    }
                    if let port = listener.port { next?.resume(returning: port.rawValue) }
                    else { next?.resume(throwing: URLError(.cannotConnectToHost)) }
                case .failed(let error):
                    pending.withLock { value in
                        defer { value = nil }
                        return value
                    }?.resume(throwing: error)
                default: break
                }
            }
            listener.newConnectionHandler = { [self] connection in
                connections.withLock { $0.append(connection) }
                connection.start(queue: queue)
                receiveHeaders(on: connection, collected: Data())
            }
            listener.start(queue: queue)
        }
    }

    func stop() {
        listener.cancel()
        connections.withLock { values in
            for connection in values { connection.cancel() }
            values.removeAll()
        }
        listener.newConnectionHandler = nil
        listener.stateUpdateHandler = nil
    }

    private func receiveHeaders(on connection: NWConnection, collected: Data) {
        connection.receive(minimumIncompleteLength: 1, maximumLength: 4096) { [self] bytes, _, complete, error in
            let request = collected + (bytes ?? Data())
            if request.range(of: Data("\r\n\r\n".utf8)) != nil {
                connection.send(content: reply, contentContext: .finalMessage, isComplete: true,
                                completion: .contentProcessed { _ in connection.cancel() })
            } else if complete || error != nil || request.count >= 4096 {
                connection.cancel()
            } else {
                receiveHeaders(on: connection, collected: request)
            }
        }
    }
}
