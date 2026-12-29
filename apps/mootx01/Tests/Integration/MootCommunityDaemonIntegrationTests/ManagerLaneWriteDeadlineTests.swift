// A live listener and a large-reply backend; the SCRAM client and stalled sockets are in ManagerLaneDeadlineClient.swift.
import AriaMCPWire
import Darwin
import Foundation
import LoopbackHTTP
import Testing
@testable import MootCommunityDaemon
import ServingLib

private let replySize = 8 * 1024 * 1024

// The backend is the lane's boundary to the ARIA dispatcher in another zone.
private final class LargeReplyBackend: ManagerLaneBackend, @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0
    var ready: Int { lock.withLock { count } }
    func isCommunityTool(_ name: String) -> Bool { false }
    func handle(_ request: JSONRPCRequest) async -> JSONRPCResponse? { nil }
    func latticeResponse() async -> HTTPResponse {
        let body = Data(repeating: 120, count: replySize)
        lock.withLock { count += 1 }
        return HTTPResponse(status: 200, body: body)
    }
    func adminEstatesResponse() async -> HTTPResponse { HTTPResponse(status: 200) }
}

@Suite("Manager lane stalled response", .timeLimit(.minutes(2)))
struct ManagerLaneWriteDeadlineTests {
    @Test func stalledReaderLosesItsConnectionAndSlot() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("manager-deadline-\(UUID())", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false)
        defer {
            do { try FileManager.default.removeItem(at: root) }
            catch { Issue.record("Could not remove manager lane fixture: \(error)") }
        }
        let gate = ManagerLaneGate(store: InMemoryManagerLaneVerifierStore(), iterations: 1,
                                   randomBytes: { Array(repeating: 1, count: $0) })
        let token = try await ManagerLaneDeadlineClient.sessionToken(gate)
        let backend = LargeReplyBackend()
        let deadline = 2
        let listener = ManagerLaneListener(router: ManagerLaneRouter(gate: gate, backend: backend),
                                           portFileDirectory: root, responseWriteDeadlineSeconds: deadline)
        do {
            let port = try listener.start()
            var stalled: [Int32] = []
            defer { stalled.forEach { close($0) } }
            for _ in 0..<16 {
                let fd = try ManagerLaneDeadlineClient.connectClient(port, smallWindow: true)
                stalled.append(fd)
                try ManagerLaneDeadlineClient.sendRequest(fd, token: token)
            }
            let started = ProcessInfo.processInfo.systemUptime
            while backend.ready < 16 && ProcessInfo.processInfo.systemUptime < started + 5 {
                try await Task.sleep(for: .milliseconds(10))
            }
            try #require(backend.ready == 16, "all answers must be ready")
            try #require(ManagerLaneDeadlineClient.probe(port).hasPrefix("HTTP/1.1 503 "), "the 17th connection must be busy")
            // Wait for the test's response write deadline before polling for a free slot.
            try await Task.sleep(for: .seconds(deadline))
            var response = try ManagerLaneDeadlineClient.probe(port)
            while response.hasPrefix("HTTP/1.1 503 ") && ProcessInfo.processInfo.systemUptime < started + Double(deadline) + 10 {
                try await Task.sleep(for: .milliseconds(100))
                response = try ManagerLaneDeadlineClient.probe(port)
            }
            let served = response.hasPrefix("HTTP/1.1 401 ") && response.contains("token_required")
            #expect(served, "fresh connection was not served after the deadline: \(response.debugDescription)")
            if served {
                try #require(await ManagerLaneDeadlineClient.waitForAllSlots(port), "stalled connections never released their slots")
                // Once every stalled connection's slot is released, writing has stopped; only kernel-buffered data remains.
                // macOS caps send buffers at 4 MiB and the client window is 4 KiB, below the 8 MiB answer.
                for fd in stalled {
                    let bytes = try ManagerLaneDeadlineClient.readToEnd(fd)
                    let headerEnd = try #require(bytes.range(of: Data("\r\n\r\n".utf8))?.upperBound)
                    #expect(bytes.count < headerEnd + replySize, "stalled connection received the full answer")
                }
            }
        } catch {
            await listener.stop()
            throw error
        }
        await listener.stop()
    }
}
