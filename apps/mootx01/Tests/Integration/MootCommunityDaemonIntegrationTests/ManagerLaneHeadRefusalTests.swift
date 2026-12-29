import AriaMCP
import Darwin
import Foundation
import GeniusLocusKit
import Mootx01TestSupport
import Testing
@testable import MootCommunityDaemon

@Suite("Manager lane head refusal")
struct ManagerLaneHeadRefusalTests {
    @Test(arguments: [
        "GET / HTTP/1.1\r\nX-A: v\nAuthorization: Bearer x\r\n\r\n",
        "GET / HTTP/1.1\r\nX-A: v\rHost: localhost\r\n\r\n",
        "GET / HTTP/1.1\nHost: localhost\r\n\r\n",
        "GET / HTTP/1.1\r\nHost : localhost\r\n\r\n",
        "GET / HTTP/1.1\r\n: v\r\n\r\n",
        "GET / HTTP/1.1\r\nX-A: v\r\n folded\r\n\r\n",
    ])
    func malformedHeadIsRefused(_ row: String) async throws {
        #expect(try await response(to: row).isEmpty)
    }

    @Test(arguments: [
        "GET / HTTP/1.1\r\nX-\u{212A}ey: v\r\n\r\n",
        "GET / HTTP/1.1\r\nX@Y: v\r\n\r\n",
        "GET / HTTP/1.1\r\nX Y: v\r\n\r\n",
    ])
    func nonTokenHeaderNameIsRefused(_ row: String) async throws {
        #expect(try await response(to: row).isEmpty)
    }

    @Test(arguments: [
        "POST /mcp HTTP/1.1\r\nContent-Length: -5\r\n\r\nabcdef",
        "POST /mcp HTTP/1.1\r\nContent-Length: +5\r\n\r\nabcdef",
        "POST /mcp HTTP/1.1\r\nContent-Length: abc\r\n\r\nabcdef",
        "POST /mcp HTTP/1.1\r\nContent-Length:\r\n\r\nabcdef",
        "POST /mcp HTTP/1.1\r\nContent-Length: 1 2\r\n\r\nabcdef",
        "POST /mcp HTTP/1.1\r\nContent-Length: \u{a0}5\r\n\r\nabcdef",
        "POST /mcp HTTP/1.1\r\nContent-Length: 5\u{3000}\r\n\r\nabcdef",
        "POST /mcp HTTP/1.1\r\nContent-Length: \u{0665}\r\n\r\nabcdef",
        "POST /mcp HTTP/1.1\r\nContent-Length: 9223372036854775808\r\n\r\nabcdef",
        "POST /mcp HTTP/1.1\r\nContent-Length: 5\r\nContent-Length: 6\r\n\r\nabcdef",
        "POST /mcp HTTP/1.1\r\nContent-Length: 5\r\ncontent-length: 6\r\n\r\nabcdef",
        "POST /mcp HTTP/1.1\r\nContent-Length: 5\r\nContent-Length: abc\r\n\r\nabcdef",
    ])
    func invalidOrDifferingContentLengthIsRefused(_ row: String) async throws {
        #expect(try await response(to: row).isEmpty)
    }

    @Test(arguments: [
        ("POST /api/lattice HTTP/1.1\r\nHost: localhost\r\nContent-Length: 005\r\nContent-Length: 5\r\n\r\nabcde", false, "HTTP/1.1 401 "),
        ("POST /api/lattice HTTP/1.1\r\nHost: localhost\r\nContent-Length: \t3\t \r\n\r\nabc", false, "HTTP/1.1 401 "),
        ("POST /api/lattice HTTP/1.1\r\nHost: localhost\r\nContent-Length: 0\r\n\r\n", false, "HTTP/1.1 401 "),
        ("POST /api/lattice HTTP/1.1\r\nHost: localhost\r\nContent-Length: 9223372036854775807\r\n\r\nabc", true, "HTTP/1.1 413 "),
    ])
    func validContentLengthFormsAreRead(_ row: (String, Bool, String)) async throws {
        #expect(try await response(to: row.0, halfClose: row.1).starts(with: row.2.utf8))
    }

    @Test func validCRLFHeadIsAnswered() async throws {
        let bytes = try await response(to: "GET /api/lattice HTTP/1.1\r\nHost: localhost\r\n\r\n")
        #expect(bytes.starts(with: "HTTP/1.1 ".utf8))
    }

    private func response(to head: String, halfClose: Bool = false) async throws -> Data {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("manager-head-\(UUID())", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false)
        defer {
            do { try FileManager.default.removeItem(at: root) }
            catch { Issue.record("Could not remove manager lane fixture: \(error)") }
        }
        let gate = ManagerLaneGate(store: InMemoryManagerLaneVerifierStore(), iterations: 1,
                                   randomBytes: { Array(repeating: 1, count: $0) })
        let dispatch = CommunityContractDispatch(state: CommunityProviderState(instanceIdentifier: UUID(), estateIdentifier: UUID()))
        let auth = try managerLaneTestAuthenticator()
        let capability = try await auth.managerLaneCapability()
        let kit = GeniusLocusKit()
        let dispatcher = ARIA_MCPDispatcher(info: .init(name: "manager-head-test", version: "1.1.0"),
                                            communityHandler: dispatch).managerLane(capability, foregroundGate: kit.foregroundGate)
        let backend = ManagerLaneAriaBackend(managerLane: dispatcher, estateKit: kit, estateHosts: [])
        let listener = ManagerLaneListener(router: ManagerLaneRouter(gate: gate, backend: backend), portFileDirectory: root)
        do {
            let port = try listener.start()
            let fd = try ManagerLaneDeadlineClient.connectClient(port)
            defer { close(fd) }
            let bytes = Array(head.utf8)
            let written = bytes.withUnsafeBytes { send(fd, $0.baseAddress, $0.count, 0) }
            try #require(written == bytes.count)
            if halfClose { try #require(shutdown(fd, SHUT_WR) == 0) }
            let response = try ManagerLaneDeadlineClient.readToEnd(fd)
            await listener.stop()
            return response
        } catch {
            await listener.stop()
            throw error
        }
    }
}
