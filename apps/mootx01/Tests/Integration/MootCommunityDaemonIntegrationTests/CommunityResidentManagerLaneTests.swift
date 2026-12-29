// One suite's tests (the resident manager lane), kept whole under the 300-line test rule.
// Joins the shipped residentServe/startManagerLane composition, real HTTP listeners,
// the published port file and the stderr line printed when the lane is unavailable.
// CLI SPEC §5.23 / INTERFACE §5.6 require publication before serving and removal/closure after serve returns. No clock is an oracle.
import Foundation
import Darwin
import Testing
@_spi(FirstPartyTestRoot) import AriaMCP
import LocusKit
import MootDaemonProvider
import Mootx01TestSupport
@_spi(Testing) import GeniusLocusKit
@testable import MootCommunityDaemon
import ServingLib

// fd 2 is process-wide; .serialized keeps this suite's tests out of its capture window.
// No other suite in MootCommunityDaemonIntegrationTests redirects fd 2; any new
// fd 2 capture in this test target must join this suite.
@Suite("Resident manager lane publishes while serving and stops with the resident", .serialized, .timeLimit(.minutes(2)))
struct CommunityResidentManagerLaneTests {
    @Test func gateStartsPublishedLaneAndServeReturnStopsIt() async throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("resident-manager-lane-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false)
        defer {
            do { try FileManager.default.removeItem(at: root) }
            catch { Issue.record("Could not remove owned resident fixture: \(error)") }
        }
        // Existing task-local seam: no environment/global override or user's catalog.
        try await EstateCatalog.$scopedConfigurationDirectory.withValue(root) {
            let dispatcher = ARIA_MCPDispatcher(
                info: .init(name: "resident-manager-lane-test", version: "1.1.0"),
                communityHandler: NoCommunityTools())
            let auth = try managerLaneTestAuthenticator()
            let gate = ManagerLaneGate(store: InMemoryManagerLaneVerifierStore(), randomBytes: { count in
                Array(repeating: 0x41, count: count)
            })
            let kit = GeniusLocusKit()
            // Reserve the first-party listener as production does. The shipped serve
            // closure, not a replacement server, takes ownership of this descriptor.
            let bound = try HTTPServer(dispatcher: dispatcher, port: 0, firstPartyAuth: nil).bind()
            let serve = CommunityResidentMain.residentServe(
                dispatcher: dispatcher, port: bound.port, firstPartyAuth: auth,
                applicationService: nil, estateKit: kit, listenFD: bound.fd, managerLaneGate: gate)
            let serving = Task {
                try await ResidentLivenessExit.withInstaller({ _ in true }) { try await serve([]) }
            }
            let configuration = URLSessionConfiguration.ephemeral
            configuration.connectionProxyDictionary = [:]
            configuration.timeoutIntervalForRequest = 60 // hang guard, not an outcome target
            let session = URLSession(configuration: configuration)
            defer { session.invalidateAndCancel() }
            do {
                // An HTTP reply is an event from the actual resident serve loop. The
                // manager lane must already be published by then; no readiness sleep.
                let url = try #require(URL(string: "http://127.0.0.1:\(bound.port)/mcp"))
                var request = URLRequest(url: url)
                request.httpMethod = "POST"
                request.setValue("application/json", forHTTPHeaderField: "Content-Type")
                request.httpBody = Data(#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#.utf8)
                let (_, response) = try await session.data(for: request)
                try #require(response is HTTPURLResponse, "the shipped resident must have served a reply")

                let file = root.appendingPathComponent("manager-lane.port")
                let text = try String(contentsOf: file, encoding: .utf8)
                let port = try #require(UInt16(text.trimmingCharacters(in: .newlines)))
                try #require(port != 0)
                #expect(text == "\(port)\n", "the published port is decimal digits and a newline")
                let attributes = try FileManager.default.attributesOfItem(atPath: file.path)
                let mode = try #require(attributes[.posixPermissions] as? NSNumber)
                #expect(mode.intValue & 0o777 == 0o600)
                let before = try Self.connection(to: port)
                #expect(before.connected, "the published lane must really listen on loopback")

                serving.cancel()
                try await serving.value
                #expect(!FileManager.default.fileExists(atPath: file.path),
                        "returning from resident serve must remove the manager lane's port file")
                let after = try Self.connection(to: port)
                #expect(!after.connected && after.error == ECONNREFUSED,
                        "the lane's TCP listener must be closed after serve returns")
            } catch {
                serving.cancel()
                _ = await serving.result
                throw error
            }
        }
    }

    @Test func residentServePrintsRefusedCapabilityAndStillServes() async throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("refused-resident-manager-lane-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false)
        defer {
            do { try FileManager.default.removeItem(at: root) }
            catch { Issue.record("Could not remove owned resident fixture: \(error)") }
        }
        try await EstateCatalog.$scopedConfigurationDirectory.withValue(root) {
            let dispatcher = ARIA_MCPDispatcher(
                info: .init(name: "resident-manager-lane-test", version: "1.1.0"),
                communityHandler: NoCommunityTools())
            let auth = try managerLaneTestAuthenticator()
            _ = try await auth.managerLaneCapability()
            let gate = ManagerLaneGate(store: InMemoryManagerLaneVerifierStore(), randomBytes: {
                Array(repeating: 0x41, count: $0)
            })
            let bound = try HTTPServer(dispatcher: dispatcher, port: 0, firstPartyAuth: nil).bind()
            let serve = CommunityResidentMain.residentServe(
                dispatcher: dispatcher, port: bound.port, firstPartyAuth: auth,
                applicationService: nil, estateKit: GeniusLocusKit(), listenFD: bound.fd, managerLaneGate: gate)
            let stderrFile = root.appendingPathComponent("stderr.txt")
            try #require(FileManager.default.createFile(atPath: stderrFile.path, contents: nil))
            let handle = try FileHandle(forWritingTo: stderrFile)
            defer { try? handle.close() }
            do {
                let saved = dup(STDERR_FILENO)
                try #require(saved >= 0)
                defer {
                    fflush(nil)
                    dup2(saved, STDERR_FILENO)
                    close(saved)
                    do {
                        try FileHandle.standardError.write(contentsOf: Data(contentsOf: stderrFile))
                    } catch {
                        Issue.record("Could not replay captured stderr: \(error)")
                    }
                }
                fflush(nil)
                try #require(dup2(handle.fileDescriptor, STDERR_FILENO) >= 0)
                let serving = Task {
                    try await ResidentLivenessExit.withInstaller({ _ in true }) { try await serve([]) }
                }
                let configuration = URLSessionConfiguration.ephemeral
                configuration.connectionProxyDictionary = [:]
                configuration.timeoutIntervalForRequest = 60
                let session = URLSession(configuration: configuration)
                defer { session.invalidateAndCancel() }
                do {
                    let url = try #require(URL(string: "http://127.0.0.1:\(bound.port)/mcp"))
                    var request = URLRequest(url: url)
                    request.httpMethod = "POST"
                    request.setValue("application/json", forHTTPHeaderField: "Content-Type")
                    request.httpBody = Data(#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#.utf8)
                    let (data, response) = try await session.data(for: request)
                    let http = try #require(response as? HTTPURLResponse)
                    #expect(http.statusCode == 200)
                    let json = try #require(JSONSerialization.jsonObject(with: data) as? [String: Any])
                    #expect(json["jsonrpc"] as? String == "2.0")
                    #expect(json["id"] as? Int == 1)
                    #expect(json.keys.contains("result"))
                    serving.cancel()
                    try await serving.value
                } catch {
                    serving.cancel()
                    _ = await serving.result
                    throw error
                }
            }
            let stderr = try String(contentsOf: stderrFile, encoding: .utf8)
            #expect(stderr.components(separatedBy: "manager lane unavailable: alreadyIssued\n").count - 1 == 1)
            #expect(!FileManager.default.fileExists(atPath: root.appendingPathComponent("manager-lane.port").path))
        }
    }

    @Test(arguments: [true, false])
    func refusedCapabilityLeavesLaneUnstarted(alreadyIssued: Bool) async throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("refused-manager-lane-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false)
        defer {
            do { try FileManager.default.removeItem(at: root) }
            catch { Issue.record("Could not remove owned resident fixture: \(error)") }
        }
        let auth = try alreadyIssued
            ? managerLaneTestAuthenticator()
            : managerLaneTestAuthenticator(testRoot: Array(repeating: 0x61, count: 31))
        if alreadyIssued { _ = try await auth.managerLaneCapability() }
        await EstateCatalog.$scopedConfigurationDirectory.withValue(root) {
            let dispatcher = ARIA_MCPDispatcher(
                info: .init(name: "resident-manager-lane-test", version: "1.1.0"),
                communityHandler: NoCommunityTools())
            let gate = ManagerLaneGate(store: InMemoryManagerLaneVerifierStore(), randomBytes: {
                Array(repeating: 0x41, count: $0)
            })
            var lines: [String] = []
            let listener = await CommunityResidentMain.startManagerLane(
                gate: gate, dispatcher: dispatcher, firstPartyAuth: auth,
                estateKit: GeniusLocusKit(), roster: [], writeUnavailableLine: { lines.append($0) })
            #expect(lines == [alreadyIssued ? "manager lane unavailable: alreadyIssued\n"
                                           : "manager lane unavailable: rootMalformed\n"])
            #expect(listener == nil)
            #expect(!FileManager.default.fileExists(atPath: root.appendingPathComponent("manager-lane.port").path))
            await listener?.stop()
        }
    }

    private static func connection(to port: UInt16) throws -> (connected: Bool, error: Int32) {
        let fd = socket(AF_INET, SOCK_STREAM, 0)
        guard fd >= 0 else { throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO) }
        defer { close(fd) }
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
        let code = result == 0 ? 0 : errno
        return (result == 0, code)
    }
}

// Only an unused tool collaborator is empty. The tested resident composition,
// password gate, port publication, TCP listeners and stop path are all real.
private struct NoCommunityTools: CommunityToolHandler {
    func isCommunityTool(_ name: String) -> Bool { false }
    var communityToolList: [ProjectedTool] { [] }
    func dispatch(name: String, arguments: JSONValue, recallPolicy: FirstPartyRecallPolicy) async throws -> JSONValue {
        throw UnexpectedToolCall()
    }
    private struct UnexpectedToolCall: Error {}
}
