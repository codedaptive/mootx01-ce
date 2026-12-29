#if os(macOS)
import AriaMCP
import Darwin
import Foundation
@_spi(Testing) import GeniusLocusKit
import LocusKit
import MootDaemonProvider
import Testing
@testable import mootx01

extension GateLivenessEffectsSerial {
    @Suite("Serve gate liveness exit", .catalogScope, .sharesProcessEnvironment, .quietOutput)
    struct ServeGateLivenessExitTests {
        @Test func deadGateEndsResidentAndRemovesMarkers() async throws {
            let scratch = try MultiEstateMountScratch()
            defer { scratch.tearDown() }
            let served = try await FormatStampFixture.provisionCurrent(at: scratch.estates.appendingPathComponent("served", isDirectory: true), name: "served")
            let alpha = try #require(try scratch.load().record(named: "alpha"))
            _ = try await FormatStampFixture.provisionCurrent(at: alpha.directory, name: "alpha")
            let events = GateLivenessEvents()
            let driver = GateLivenessDriver()
            let effects = ResidentLivenessExit.Effects.live(
                detach: ResidentLivenessExit.Effects.production.handOff,
                logLine: { events.append(.log($0)) },
                writeStandardOutput: { events.append(.report(String(decoding: $0, as: UTF8.self))) },
                removeItem: { events.append(.remove($0)); try FileManager.default.removeItem(at: $0) },
                exitProcess: { events.append(.terminate($0)) })

            let run = try await ResidentLivenessExit.withInstaller(driver.installer) {
                try await ResidentLivenessExit.withEffects(effects) {
                    try await FormatStampFixture.withSubjectRiderOff {
                        try await ServeMounts.$registeredIdentityKeyStoreOverride.withValue(InMemoryEstateIdentityKeyStore()) {
                            try await ServeCommand.$residentServeOverride.withValue({ roster in
                                let deadline = ContinuousClock.now + .seconds(120)
                                while roster.contains(where: { $0.dutyState != .running }) && ContinuousClock.now < deadline {
                                    try await Task.sleep(for: .milliseconds(10))
                                }
                                #expect(roster.map(\.dutyState) == [.running, .running])
                                #expect(FileManager.default.fileExists(atPath: served.pidURL.path))
                                let caller = pthread_mach_thread_np(pthread_self())
                                driver.stall(for: .seconds(930))
                                #expect(events.waitForTermination(), "the installed reporter must terminate")
                                let reason = "gate-liveness: no request completed for 930s with the request gate full (bound 900s, maxConcurrent 1, maxQueued 0)"
                                let line = "{\"mode\":\"resident\",\"moduleDigest\":\"\(ProviderSelfReport.moduleDigest())\",\"outcome\":\"gate-liveness-exit\",\"reason\":\"\(reason)\"}\n"
                                #expect(events.value == [.log("mootx01 serve fatal: \(reason); exiting 75 so launchd restarts it"), .report(line), .remove(served.pidURL), .remove(alpha.pidURL), .terminate(75)])
                                #expect(events.threads.count == 5 && events.threads.allSatisfy { $0 != caller })
                                #expect(!FileManager.default.fileExists(atPath: served.pidURL.path))
                            }) {
                                try await MultiEstateMountCLI.run(["serve", "--http", "\(MountSkipServe.port)", "--db", served.directory.path, "--mount", "alpha"], in: scratch, timeout: MountSkipServe.timeout)
                            }
                        }
                    }
                }
            }
            #expect(!run.timedOut)
            #expect(run.exit == 0)
            #expect(events.value.contains(.terminate(75)))
            #expect(!FileManager.default.fileExists(atPath: alpha.pidURL.path))
        }
    }
}
#endif
