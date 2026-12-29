#if os(macOS)
@_spi(FirstPartyTestRoot) import AriaMCP
import Darwin
import Foundation
@_spi(Testing) import GeniusLocusKit
import LocusKit
import MootDaemonProvider
import Testing
@testable import MootCommunityDaemon
import ServingLib
import SubstrateKernel

extension GateLivenessEffectsSerial {
    @Suite("Community resident gate liveness exit", .sharesProcessEnvironment)
    struct CommunityResidentGateLivenessExitTests {
        @Test func stalledGateRemovesPublishedPortBeforeResidentStops() async throws {
            let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
            try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false)
            defer { try? FileManager.default.removeItem(at: root) }
            let marker = root.appendingPathComponent("manager-lane.port")
            let driver = GateLivenessDriver()
            let events = GateLivenessEvents()
            let effects = ResidentLivenessExit.Effects.live(
                detach: ResidentLivenessExit.Effects.production.handOff,
                logLine: { events.append(.log($0)) },
                writeStandardOutput: { events.append(.report(String(decoding: $0, as: UTF8.self))) },
                removeItem: { events.append(.remove($0)); try FileManager.default.removeItem(at: $0) },
                exitProcess: { events.append(.terminate($0)) })

            try await ResidentLivenessExit.withInstaller(driver.installer) {
                try await ResidentLivenessExit.withEffects(effects) {
                    try await EstateCatalog.$scopedConfigurationDirectory.withValue(root) {
                        let dispatcher = ARIA_MCPDispatcher(info: .init(name: "liveness-test", version: "1.1.0"), communityHandler: EmptyCommunityTools())
                        let auth = try Self.authenticator()
                        let gate = ManagerLaneGate(store: InMemoryManagerLaneVerifierStore(), randomBytes: { Array(repeating: 0x41, count: $0) })
                        let bound = try HTTPServer(dispatcher: dispatcher, port: 0, firstPartyAuth: nil).bind()
                        let serve = CommunityResidentMain.residentServe(dispatcher: dispatcher, port: bound.port, firstPartyAuth: auth, applicationService: nil, estateKit: GeniusLocusKit(), listenFD: bound.fd, managerLaneGate: gate)
                        let serving = Task { try await serve([]) }
                        let config = URLSessionConfiguration.ephemeral
                        config.connectionProxyDictionary = [:]
                        config.timeoutIntervalForRequest = 60
                        let session = URLSession(configuration: config)
                        defer { session.invalidateAndCancel() }
                        do {
                            let url = try #require(URL(string: "http://127.0.0.1:\(bound.port)/mcp"))
                            var request = URLRequest(url: url)
                            request.httpMethod = "POST"
                            request.setValue("application/json", forHTTPHeaderField: "Content-Type")
                            request.httpBody = Data(#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#.utf8)
                            let (_, response) = try await session.data(for: request)
                            try #require(response is HTTPURLResponse)
                            #expect(FileManager.default.fileExists(atPath: marker.path))
                            let caller = pthread_mach_thread_np(pthread_self())
                            driver.stall(for: .seconds(930))
                            let terminated = events.waitForTermination()
                            #expect(terminated, "the installed reporter must terminate")
                            let reason = "gate-liveness: no request completed for 930s with the request gate full (bound 900s, maxConcurrent 1, maxQueued 0)"
                            let line = "{\"mode\":\"resident\",\"moduleDigest\":\"\(ProviderSelfReport.moduleDigest())\",\"outcome\":\"gate-liveness-exit\",\"reason\":\"\(reason)\"}\n"
                            #expect(events.value == [.log("mootx01-daemon resident fatal: \(reason); exiting 75 so launchd restarts it"), .report(line), .remove(marker), .terminate(75)])
                            if case let .report(actual)? = events.value.dropFirst().first {
                                let report = try JSONDecoder().decode(GateLivenessReport.self, from: Data(actual.utf8))
                                #expect(report.moduleDigest == ProviderSelfReport.moduleDigest())
                            }
                            #expect(events.threads.count == 4 && events.threads.allSatisfy { $0 != caller })
                            #expect(!FileManager.default.fileExists(atPath: marker.path))
                            serving.cancel()
                            try await serving.value
                        } catch {
                            serving.cancel()
                            _ = await serving.result
                            throw error
                        }
                    }
                }
            }
        }

        private static func authenticator() throws -> FirstPartyAuthServer {
            let root = Array(repeating: UInt8(0x61), count: 32)
            var descriptor = FirstPartyDescriptor(schemaVersion: 2, providerIdentifier: ServingProfile.mootx01.providerIdentifier, serviceIdentifier: ServingProfile.mootx01.serviceIdentifier, endpoint: ServingProfile.mootx01.endpoint, authProtocol: FirstPartyAuthProtocol.authProtocolIdentifier, authKeyIdentifier: ServingProfile.mootx01.authKeyIdentifier, publishedAt: 1_766_000_000, instanceIdentifier: UUID(), estateIdentifier: UUID(), binaryVersion: "1.1.0", contractRevision: FirstPartyAuthProtocol.contractRevision, mcpProtocolVersion: FirstPartyAuthProtocol.mcpProtocolVersion, capabilities: [], credentialGeneration: 1, descriptorGeneration: 1, descriptorMAC: [])
            descriptor.descriptorMAC = GrantHKDF.hmac(key: FirstPartyAuthProtocol.descriptorKey(installationRoot: root, profile: .mootx01), data: descriptor.macInput(profile: .mootx01))
            try #require(descriptor.verifyMAC(installationRoot: root, profile: .mootx01))
            return FirstPartyAuthServer(testRoot: root, descriptor: descriptor, serverName: "liveness-test", now: { 1_766_000_000 }, randomBytes: { Array(repeating: 0x42, count: $0) })
        }
    }
}

private struct EmptyCommunityTools: CommunityToolHandler {
    func isCommunityTool(_ name: String) -> Bool { false }
    var communityToolList: [ProjectedTool] { [] }
    func dispatch(name: String, arguments: JSONValue, recallPolicy: FirstPartyRecallPolicy) async throws -> JSONValue { throw Failure() }
    private struct Failure: Error {}
}
#endif
